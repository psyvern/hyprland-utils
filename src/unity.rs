use std::{collections::HashMap, fs::File, path::PathBuf};

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Project {
    title: String,
    last_modified: u64,
    path: PathBuf,
}

#[derive(Deserialize)]
struct Projects {
    schema_version: String,
    data: HashMap<String, Project>,
}

pub fn get_unity_project(title: &str) -> Option<PathBuf> {
    let path = dirs::config_dir()?
        .join("unityhub")
        .join("projects-v1.json");
    println!("{path:?}");
    let file = File::open(path).ok()?;
    let projects: Projects = serde_json::from_reader(file).unwrap();

    projects
        .data
        .into_values()
        .find(|x| x.title == title)
        .map(|x| x.path)
}
