use crate::http;
use anyhow::Result;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FabricJson {
    pub id: String,
    pub main_class: String,
    pub libraries: Vec<FabricLibrary>,
}

#[derive(Deserialize)]
pub struct FabricLibrary {
    pub name: String,
    pub url: String,
}

pub fn download_fabric(mc: &str) -> Result<FabricJson> {
    let meta = format!("https://meta.fabricmc.net/v2/versions/loader/{mc}");
    let loaders: serde_json::Value = serde_json::from_str(&ureq::get(&meta).call()?.into_string()?)?;
    let loader = &loaders.as_array().unwrap()[0];

    let loader_ver = loader["loader"]["version"].as_str().unwrap();
    let url = format!("https://meta.fabricmc.net/v2/versions/loader/{mc}/{loader_ver}/profile/json");

    //let json_path = out.join(format!("versions/{id}/{id}.json"));
    http::download_json(&url)
}
