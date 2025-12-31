use serde::Serialize;
use std::{fs::File, io::BufWriter, path::Path};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FinalJson {
    pub id: String,
    pub main_class: String,
    pub libraries: Vec<Library>,
}

#[derive(Serialize)]
pub struct Library {
    pub name: String,
}

pub fn save_final_json(json: &FinalJson, path: &Path) -> anyhow::Result<()> {
    let file = File::create(path)?;
    let writer = BufWriter::new(file);
    serde_json::to_writer_pretty(writer, json)?;
    Ok(())
}
