use crate::http;
use anyhow::Result;
use rayon::prelude::*;
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct AssetIndex {
    objects: std::collections::HashMap<String, Asset>,
}

#[derive(Deserialize)]
struct Asset {
    hash: String,
}

pub fn download_assets(ver: &crate::vanilla_version::VanillaJson, out: &Path) -> Result<()> {
    let idx_path = out.join(format!("assets/indexes/{}.json", ver.asset_index.id));
    http::download(&ver.asset_index.url, &idx_path)?;

    let idx: AssetIndex = serde_json::from_slice(&std::fs::read(idx_path)?)?;

    idx.objects
        .values()
        .par_bridge() // important: HashMap → parallel iterator
        .try_for_each(|asset| -> Result<()> {
            let h = &asset.hash;
            let url = format!("https://resources.download.minecraft.net/{}/{}", &h[..2], h);
            let out_path = out.join(format!("assets/objects/{}/{}", &h[..2], h));
            http::download(&url, &out_path)?;
            Ok(())
        })?;

    Ok(())
}
