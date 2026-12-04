//! 🪜️ Checks declared preparation and its reported outputs against the issued graph observations.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io;

#[derive(Deserialize)]
pub(super) struct Observation {
    manifest: String,
    directory: String,
    script: String,
    command: Vec<String>,
    exists: bool,
    registered: Vec<String>,
    project: Option<Project>,
}

#[derive(Deserialize)]
struct Project { name: String, manifest: String, root: String, targets: Vec<Target> }

#[derive(Deserialize)]
struct Target { name: String, command: String, outputs: Vec<String> }

#[derive(Deserialize, Serialize)]
struct Declaration { file: String, key: String }

#[derive(Deserialize)]
pub(super) struct Publication {
    id: String,
    declared: Vec<String>,
    published: Vec<String>,
    declarations: Vec<Declaration>,
}

fn normalize(path: &str) -> String {
    let mut segments = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => (),
            ".." => { segments.pop(); },
            _ => segments.push(segment),
        }
    }
    segments.join("/")
}

fn finding(code: &str, id: &str, path: &str, declarations: &[Declaration]) -> Value {
    json!({"law":"preparation","code":code,"severity":"error","subject":id,"path":path,"declarations":declarations})
}

pub(super) fn evaluate(observations: Vec<Observation>, check: &dyn Fn() -> io::Result<()>) -> io::Result<Vec<Value>> {
    observations.into_iter().map(|row| {
        check()?;
        let command = row.command.join(" ");
        let id = format!("{}#{command}", row.directory);
        let mut declarations = vec![Declaration { file: row.manifest, key: "package.metadata.semio.preparation".into() }];
        let failed = |code: &str, path: &str, declarations: &[Declaration]| Ok(json!({"finding":finding(code,&id,path,declarations)}));
        if !row.exists {
            return failed("preparation-script-missing", &row.script, &declarations);
        }
        if !row.command.first().is_some_and(|first| row.registered.contains(first)) {
            return failed("preparation-command-unregistered", &row.script, &declarations);
        }
        let root = row.script.rsplit_once('/').map_or("", |(directory, _)| directory);
        let expected = format!("repo ./📜️script.ts {command}");
        let Some((project, target)) = row.project.as_ref().and_then(|project| {
            project.targets.iter().find(|target| target.command == expected).map(|target| (project, target))
        }) else {
            return failed("preparation-target-missing", if root.is_empty() { "." } else { root }, &declarations);
        };
        let mut declared = Vec::new();
        for path in &target.outputs {
            check()?;
            if !path.starts_with('!') {
                let expanded = path.split("{workspaceRoot}").map(|part| part.replace("{projectRoot}", &project.root)).collect::<String>();
                declared.push(normalize(&expanded));
            }
        }
        declarations.push(Declaration { file: project.manifest.clone(), key: format!("targets.{}.outputs", target.name) });
        if declared.is_empty() {
            return failed("preparation-result-undeclared", &format!("{}:{}", project.name, target.name), &declarations);
        }
        Ok(json!({"step":{"id":id,"directory":row.directory,"script":row.script,"command":row.command,
                          "project":project.name,"target":target.name,"declared":declared},"declarations":declarations}))
    }).collect()
}

pub(super) fn publication(row: Publication, check: &dyn Fn() -> io::Result<()>) -> io::Result<Vec<Value>> {
    let mut published = Vec::new();
    for path in row.published {
        check()?;
        published.push(normalize(&path));
    }
    let ordered = |mut paths: Vec<String>| {
        paths.sort_unstable_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
        paths.dedup();
        paths
    };
    let published = ordered(published);
    if published.join("\0") == ordered(row.declared).join("\0") { return Ok(Vec::new()); }
    let text = published.join(", ");
    Ok(vec![finding("preparation-result-mismatch", &row.id, if text.is_empty() { "nothing" } else { &text }, &row.declarations)])
}
