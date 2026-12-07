use serde::{Deserialize, Serialize};
use std::{collections::HashSet, env, fs, path::PathBuf};

#[derive(Deserialize, Serialize)]
struct Passage {
    #[serde(default)]
    category: String,
    content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    attribution: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    explanation: Option<String>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let packs = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/packs");
    println!("cargo:rerun-if-changed={}", packs.display());

    let mut files = fs::read_dir(&packs)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()?;
    files.retain(|path| path.extension().is_some_and(|ext| ext == "json"));
    files.sort();

    let mut passages = Vec::new();
    let mut seen = HashSet::new();
    for file in files {
        let pack: Vec<Passage> = serde_json::from_reader(fs::File::open(&file)?)
            .map_err(|error| format!("{}: {error}", file.display()))?;
        for mut passage in pack {
            let key = (passage.category.clone(), passage.content.trim().to_lowercase());
            if key.1.is_empty() || !seen.insert(key) {
                continue;
            }
            if passage.category.is_empty() {
                passage.category = "general".into();
            }
            for field in [&mut passage.attribution, &mut passage.language, &mut passage.explanation] {
                if field.as_deref() == Some("") {
                    *field = None;
                }
            }
            passages.push(passage);
        }
    }

    if passages.is_empty() {
        return Err("no passages in data/packs".into());
    }
    let output = PathBuf::from(env::var_os("OUT_DIR").ok_or("OUT_DIR is missing")?);
    fs::write(output.join("texts.json"), serde_json::to_vec(&passages)?)?;
    Ok(())
}
