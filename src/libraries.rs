use crate::{http, log, vanilla_version::Library};
use anyhow::Result;
use rayon::prelude::*;
use std::{fs, path::Path};

pub fn download_libraries(
    ver: &crate::vanilla_version::VanillaJson,
    version_prefix: &str,
    os: &str,
    out: &Path,
) -> Result<Vec<String>> {
    ver.libraries
        .par_iter()
        .filter(|lib| allowed(lib, os))
        .map(|lib| -> Result<String> {
            let out_path = out.join("libraries").join(&lib.downloads.artifact.path);

            log::downloading(&lib.downloads.artifact.path);
            http::download(&lib.downloads.artifact.url, &out_path)?;
            log::done(&lib.downloads.artifact.path);

            if lib.name.contains("natives") {
                extract_native(&out_path, &out.join("versions").join(version_prefix).join("natives"))?;
            }

            Ok(lib.name.clone())
        })
        .collect()
}

pub fn download_fabric_libraries(fabric: &crate::fabric_version::FabricJson, libraries_dir: &Path) -> Result<()> {
    fabric.libraries.par_iter().try_for_each(|lib| -> Result<()> {
        let base = &lib.url;

        let path = maven_path(&lib.name);
        let url = format!("{base}{path}");
        let out_path = libraries_dir.join("libraries").join(&path);

        log::downloading(&path);
        http::download(&url, &out_path)?;
        log::done(&path);

        Ok(())
    })?;

    Ok(())
}

// ------------------- Helpers -------------------
fn maven_path(name: &str) -> String {
    let mut it = name.split(':');
    let group = it.next().unwrap().replace('.', "/");
    let artifact = it.next().unwrap();
    let version = it.next().unwrap();

    format!("{group}/{artifact}/{version}/{artifact}-{version}.jar")
}

fn allowed(lib: &Library, os: &str) -> bool {
    if lib.rules.is_none() {
        return true;
    }

    let mut allow = false;
    for rule in lib.rules.as_ref().unwrap() {
        let mut os_match = true;
        if let Some(rule_os) = &rule.os {
            if let Some(name) = rule_os.get("name") {
                os_match = name.as_str() == os;
            }
        }

        if os_match {
            allow = rule.action == "allow";
        }
    }
    allow
}

fn extract_native(jar: &Path, out: impl AsRef<Path>) -> Result<()> {
    let f = fs::File::open(jar)?;
    let mut zip = zip::ZipArchive::new(f)?;

    for i in 0..zip.len() {
        let mut file = zip.by_index(i)?;
        let name = file.name();

        // Only extract platform-specific files (.so / .dll / .dylib)
        if !name.ends_with(".so") && !name.ends_with(".dll") && !name.ends_with(".dylib") {
            continue;
        }

        let spl = name.split('/');
        let n = spl.last().to_owned().unwrap();

        let out = out.as_ref().join(n);
        println!("{}", out.display());
        if out.exists() {
            return Ok(());
        }

        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent)?;
        }

        std::io::copy(&mut file, &mut fs::File::create(out)?)?;
    }

    Ok(())
}
