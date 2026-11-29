use std::fs::File;

use serde::Deserialize;
use url::Url;

#[derive(Deserialize)]
struct Workspace {
    folder: Url,
}

pub fn from_dir_name(dir_name: &str) -> Option<Url> {
    let dir = dirs::config_dir()?
        .join("Visual Studio Code")
        .join("User")
        .join("workspaceStorage");

    dir.read_dir()
        .ok()?
        .flatten()
        .flat_map(|x| {
            let workspace = x.path().join("workspace.json");
            let workspace = File::open(workspace).ok()?;
            let workspace: Workspace = serde_json::from_reader(workspace).ok()?;

            if workspace.folder.path_segments()?.next_back()? == dir_name {
                Some((
                    workspace.folder,
                    x.metadata().ok().and_then(|x| x.modified().ok()),
                ))
            } else {
                None
            }
        })
        .max_by_key(|x| x.1)
        .map(|x| x.0)
}
