//! 🕸️ Physically discovers declared WASM compilation outputs in repository projects.

use super::{policy, Scan};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

const PROJECT: &str = "📋️project.json";

/// 📇️ The owner and declaration publication record of one importable binding.
#[derive(Debug, PartialEq, Eq)]
pub struct Producer {
    pub target: String,
    pub record: String,
    pub declarations: Option<String>,
    pub managed_declaration: Option<(String, String)>,
}

fn read_project(path: &Path) -> io::Result<Option<Value>> {
    let maximum = policy()["maximumProjectBytes"].as_u64().unwrap();
    let mut source = String::new();
    File::open(path)?.take(maximum + 1).read_to_string(&mut source)?;
    if source.len() as u64 > maximum { return Err(io::Error::other("WASM producer project exceeds byte limit")); }
    if !source.contains("wasmPackageSourceV1") { return Ok(None); }
    serde_json::from_str(&source).map(Some).map_err(io::Error::other)
}

fn project(scan: &Scan<'_>, path: &Path, rows: &mut BTreeMap<String, Producer>) -> io::Result<()> {
    let Some(document) = read_project(path)? else { return Ok(()) };
    let (Some(name), Some(targets)) = (document["name"].as_str(),document["targets"].as_object()) else { return Ok(()) };
    let folder = path.parent().unwrap().strip_prefix(&scan.root).map_err(io::Error::other)?;
    for (target, row) in targets {
        let binding = &row["metadata"]["semio"]["wasmPackageSourceV1"];
        let Some(outputs) = binding["compileOutputs"].as_array() else { continue };
        let record = folder.join(".🧾️store").join(format!("{target}.json"));
        let relative = record.to_str().ok_or_else(|| io::Error::other("Portable WASM publication path required"))?;
        let relative = relative.replace('\\', "/");
        super::parts(&relative)?;
        for item in outputs {
            let Some(specifier) = item["specifier"].as_str() else { continue };
            let managed_declaration = binding["sourceOwner"].as_str()
                .zip(item["managedDeclaration"].as_str()).map(|(owner, file)| (owner.to_owned(), file.to_owned()));
            rows.insert(specifier.into(),Producer {
                target: format!("{name}:{target}"), record: relative.clone(),
                declarations: item["declarations"].as_str().map(str::to_owned), managed_declaration,
            });
        }
    }
    Ok(())
}

fn visit(
    scan: &mut Scan<'_>, directory: &Path, excluded: &HashSet<&str>, rows: &mut BTreeMap<String, Producer>,
) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        scan.checkpoint()?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if name.starts_with('.') || excluded.contains(name) { continue; }
        let kind = entry.file_type()?;
        if kind.is_dir() || kind.is_file() && name == PROJECT {
            let path = entry.path();
            if !scan.bounded(&path) || scan.stat(&path)?.is_none() { continue; }
            if kind.is_dir() { visit(scan,&path,excluded,rows)?; }
            else { project(scan,&path,rows)?; }
        }
    }
    Ok(())
}

/// 🔍️ Indexes WASM imports only within the typecheck policy's declared project roots.
pub fn discover(
    root: &Path, roots: &[&str], excluded: &[&str], cancelled: &dyn Fn() -> bool,
) -> io::Result<BTreeMap<String, Producer>> {
    let mut scan = Scan::new(root,cancelled)?;
    scan.remaining = policy()["maximumProjectEntries"].as_u64().unwrap();
    let excluded = excluded.iter().copied().collect();
    let mut rows = BTreeMap::new();
    for root in roots {
        if let Some((path,facts)) = scan.explicit(root)? {
            if facts.is_dir() { visit(&mut scan,&path,&excluded,&mut rows)?; }
        }
    }
    Ok(rows)
}
