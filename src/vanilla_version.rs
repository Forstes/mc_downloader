use crate::http;
use anyhow::Result;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VanillaJson {
    pub id: String,
    pub main_class: String,
    pub downloads: Downloads,
    pub libraries: Vec<Library>,
    pub asset_index: AssetIndex,
}

#[derive(Deserialize)]
pub struct Downloads {
    pub client: Download,
}

#[derive(Deserialize)]
pub struct Download {
    pub url: String,
}

#[derive(Deserialize)]
pub struct AssetIndex {
    pub id: String,
    pub url: String,
}

#[derive(Deserialize)]
pub struct Library {
    pub name: String,
    pub rules: Option<Vec<Rule>>,
    pub downloads: LibraryDownloads,
}

#[derive(Deserialize)]
pub struct LibraryDownloads {
    pub artifact: Artifact,
}

#[derive(Deserialize)]
pub struct Artifact {
    pub path: String,
    pub url: String,
}

#[derive(Deserialize)]
pub struct Rule {
    pub action: String,
    pub os: Option<std::collections::HashMap<String, String>>,
}

pub fn download_version(ver: &str) -> Result<VanillaJson> {
    let manifest = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
    let data: serde_json::Value = serde_json::from_str(&ureq::get(manifest).call()?.into_string()?)?;

    let url = data["versions"].as_array().unwrap().iter().find(|v| v["id"] == ver).unwrap()["url"]
        .as_str()
        .unwrap();

    let version: VanillaJson = http::download_json(url)?;

    Ok(version)
}
