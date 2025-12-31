use anyhow::{Context, Result};
use std::{
    fs,
    io::{self, Read},
    path::Path,
    thread,
    time::Duration,
};

use crate::log;

const MAX_RETRIES: usize = 5;
const BACKOFF_MS: u64 = 500;

pub fn download(url: &str, out: &Path) -> Result<()> {
    if out.exists() {
        return Ok(());
    }

    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent)?;
    }

    let tmp = out.with_extension("part");
    let name = out.file_name().unwrap().to_string_lossy();

    log::downloading(&name);

    for attempt in 1..=MAX_RETRIES {
        match try_download(url) {
            Ok(mut reader) => {
                let mut file = fs::File::create(&tmp)?;
                io::copy(&mut reader, &mut file)?;

                fs::rename(&tmp, out)?;
                log::done(&name);
                return Ok(());
            }
            Err(e) => {
                let _ = fs::remove_file(&tmp);
                log::retry(&name, attempt);

                if attempt == MAX_RETRIES {
                    return Err(e).with_context(|| format!("failed to download {url}"));
                }

                thread::sleep(Duration::from_millis(BACKOFF_MS * attempt as u64));
            }
        }
    }

    unreachable!()
}

pub fn download_json<T: serde::de::DeserializeOwned>(url: &str) -> Result<T> {
    for attempt in 1..=MAX_RETRIES {
        match try_download(url) {
            Ok(resp) => {
                return Ok(serde_json::from_reader(resp)?);
            }
            Err(e) => {
                if attempt == MAX_RETRIES {
                    return Err(e).with_context(|| format!("failed to download {url}"));
                }

                thread::sleep(Duration::from_millis(BACKOFF_MS * attempt as u64));
            }
        }
    }

    unreachable!()
}

fn try_download(url: &str) -> Result<Box<dyn Read + Send + Sync + 'static>> {
    let resp = ureq::get(url)
        .set("User-Agent", "mc-offline-bundler/0.1")
        .timeout(Duration::from_secs(180))
        .call()
        .context("request failed")?;

    Ok(resp.into_reader())
}

pub fn url_exists(url: &str) -> bool {
    match ureq::head(url).call() {
        Ok(resp) => resp.status() == 200,
        Err(ureq::Error::Status(404, _)) => false,
        Err(_) => false, // treat other errors as false for skipping
    }
}
