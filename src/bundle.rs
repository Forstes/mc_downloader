use crate::{
    assets, fabric_version,
    json::{FinalJson, Library},
    libraries, vanilla_version,
};
use anyhow::Result;
use clap::ValueEnum;
use std::path::Path;

#[derive(Clone, ValueEnum)]
pub enum Loader {
    Vanilla,
    Fabric,
}

pub struct Target {
    pub os: String,
    pub arch: String,
}

use crate::log;

pub fn build_bundle(mc_version: &str, loader: Loader, target: Target, out: impl AsRef<Path>) -> Result<()> {
    let out = out.as_ref();

    log::stage("Downloading vanilla");

    let version_prefix = match loader {
        Loader::Fabric => &format!("Fabric {}", mc_version),
        _ => mc_version,
    };

    let vanilla = vanilla_version::download_version(mc_version)?;
    download_client_jar(version_prefix, &vanilla.downloads.client.url, out)?;
    let downloaded_libs = libraries::download_libraries(&vanilla, version_prefix, &target.os, out)?;
    assets::download_assets(&vanilla, out)?;

    let mut json = FinalJson {
        id: vanilla.id,
        main_class: vanilla.main_class,
        libraries: downloaded_libs.iter().map(|itm| Library { name: itm.clone() }).collect(),
    };

    if let Loader::Fabric = loader {
        log::stage("Downloading Fabric");
        let fabric = fabric_version::download_fabric(mc_version)?;
        libraries::download_fabric_libraries(&fabric, out)?;

        json.id = fabric.id;
        json.main_class = fabric.main_class;
        json.libraries
            .extend(fabric.libraries.iter().map(|itm| Library { name: itm.name.clone() }));
    }

    let json_path = out.join(format!("versions/{version_prefix}/{version_prefix}.json"));

    crate::json::save_final_json(&json, &json_path)
}

pub fn download_client_jar(version_prefix: &str, url: &str, out: &Path) -> Result<()> {
    let jar_path = out.join(format!("versions/{version_prefix}/{version_prefix}.jar"));
    crate::http::download(url, &jar_path)
}
