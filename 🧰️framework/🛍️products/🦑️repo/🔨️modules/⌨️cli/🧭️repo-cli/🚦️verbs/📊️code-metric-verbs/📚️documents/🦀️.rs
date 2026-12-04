//! 📚 Technology documents projected from the selected checkout.

use semio_framework_filesystem_workspace::Workspace;
use semio_framework_repo_cli_command_framework::{CliError, Invocation};
use semio_framework_repo_codebase::Codebase;
use semio_framework_repo_todos::{parse_todo_comments, parse_todo_markdown, TODO_MARKDOWN_NAME, TODO_SCAN_EXTENSIONS};
use std::fmt::Write as _;
use std::time::{Duration, Instant};

#[path = "🔎️extract/🦀️.rs"]
mod extract;

fn read_text(workspace: &Workspace, path: &str, cancelled: &dyn Fn() -> bool) -> Result<Option<String>, String> {
    let mut bytes = Vec::new();
    let exists = workspace
        .observe_optional_bytes(path, u64::MAX, cancelled, &mut |chunk| bytes.extend_from_slice(chunk))
        .map_err(|error| error.to_string())?;
    if !exists {
        return Ok(None);
    }
    String::from_utf8(bytes).map(Some).map_err(|error| format!("{path}: {error}"))
}

fn append_todos(body: &mut String, codebase: &Codebase, path: &str, line: &[u8]) -> Result<(), String> {
    let line = std::str::from_utf8(line).map_err(|error| format!("{path}: {error}"))?;
    let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
    let todos = if name == TODO_MARKDOWN_NAME { parse_todo_markdown(line, parent) } else { parse_todo_comments(line, path) };
    for todo in todos {
        let uri = codebase.build_file_id(path);
        writeln!(body, "\n## [{path}](repo://file/{uri})\n\n### TODO: {}", todo.name).unwrap();
        if !todo.description.is_empty() {
            writeln!(body, "{}", todo.description).unwrap();
        }
    }
    Ok(())
}

fn read_todos(
    workspace: &Workspace,
    codebase: &Codebase,
    path: &str,
    body: &mut String,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), String> {
    let mut pending = Vec::new();
    let mut result = Ok(());
    workspace
        .observe_bytes(path, u64::MAX, cancelled, &mut |chunk| {
            if result.is_err() {
                return;
            }
            for part in chunk.split_inclusive(|byte| *byte == b'\n') {
                if let Some(line) = part.strip_suffix(b"\n") {
                    if pending.is_empty() {
                        result = append_todos(body, codebase, path, line);
                    } else {
                        pending.extend_from_slice(line);
                        result = append_todos(body, codebase, path, &pending);
                        pending.clear();
                    }
                    if result.is_err() {
                        break;
                    }
                } else {
                    pending.extend_from_slice(part);
                }
            }
        })
        .map_err(|error| error.to_string())?;
    result?;
    if !pending.is_empty() {
        append_todos(body, codebase, path, &pending)?;
    }
    Ok(())
}

pub(super) fn generate(invocation: &mut Invocation<'_>, output: &str) -> Result<(), CliError> {
    let started = Instant::now();
    let timeout = invocation.config.timeout_nanoseconds;
    let cancelled = || timeout > 0 && started.elapsed() >= Duration::from_nanos(timeout as u64);
    let name = invocation.arg(0);
    let root = invocation.root();
    let workspace = Workspace::new(&root).map_err(|error| CliError::Message(error.to_string()))?;
    let codebase = Codebase::new(&root);
    let technology = codebase
        .technologies()
        .into_iter()
        .find(|row| row.name == name)
        .ok_or_else(|| CliError::Message(format!("Technology not found / Technologie nicht gefunden: {name}")))?;
    let directories: Vec<_> = technology.bundles.iter().flatten().map(|bundle| bundle.root.as_str()).collect();
    let kind = match output {
        "docs" => Some(extract::Kind::Docs),
        "requirements" => Some(extract::Kind::Requirements),
        _ => None,
    };
    let (heading, destination) = match kind {
        Some(extract::Kind::Docs) => ("📚 Docs", "DOCS.md"),
        Some(extract::Kind::Requirements) => ("💯 Requirements", "SPECS.md"),
        None => ("🔳 TODOs", "TODOS.md"),
    };
    let mut body = format!("# {heading}\n");
    let mut sources = String::new();
    let mut bundle_docs = Vec::new();
    let mut extensions = TODO_SCAN_EXTENSIONS.to_vec();
    if let Some(kind) = kind {
        extensions =
            semio_framework_repo_languages::table().languages.iter().flat_map(|lang| lang.extensions.iter().map(String::as_str)).collect();
        extensions.push(".md");
        let readme = |out: &mut String, directory: &str, entity: &str, id: String| -> Result<(), CliError> {
            let path = format!("{directory}/README.md");
            if let Some(text) = read_text(&workspace, &path, &cancelled).map_err(CliError::Message)? {
                extract::entry(out, entity, &id, &extract::markdown(&text, kind));
            }
            Ok(())
        };
        readme(&mut body, &technology.root, "technology", codebase.technology_id(&technology))?;
        for bundle in technology.bundles.iter().flatten() {
            let mut section = String::new();
            readme(&mut section, &bundle.root, "bundle", codebase.bundle_id(bundle))?;
            bundle_docs.push(section);
        }
    }
    let mut outcome = Ok(());
    let mut progress = started;
    let mut files = 0;
    let completed = codebase.visit_bundle_files(&directories, &extensions, &mut || !cancelled(), &mut |bundle, path| {
        if semio_framework_repo_codebase::is_generated_folder(path) {
            return true;
        }
        outcome = match kind {
            None => read_todos(&workspace, &codebase, path, &mut body, &cancelled),
            Some(kind) => {
                let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
                let folder = name == "README.md" && !directories.contains(&parent) && parent != technology.root;
                let source = matches!(
                    semio_framework_repo_model::derive_file_kind(name),
                    semio_framework_repo_model::FileKind::Code | semio_framework_repo_model::FileKind::Script
                );
                if !folder && !source {
                    return true;
                }
                read_text(&workspace, path, &cancelled).map(|text| {
                    if let Some(text) = text {
                        if folder {
                            extract::entry(&mut bundle_docs[bundle], "folder", &codebase.build_folder_id(parent), &extract::markdown(&text, kind));
                        } else {
                            extract::source(&mut sources, &text, path, &codebase.build_file_id(path), kind);
                        }
                    }
                })
            }
        };
        files += 1;
        if progress.elapsed() >= Duration::from_secs(1) {
            let _ = writeln!(invocation.err, "{heading} · {files} · {path}");
            progress = Instant::now();
        }
        outcome.is_ok()
    });
    outcome.map_err(CliError::Message)?;
    if !completed || cancelled() {
        return Err(CliError::Message("Timeout / Zeitlimit".into()));
    }
    for section in bundle_docs { body.push_str(&section); }
    body.push_str(&sources);
    let destination = format!("{}/{destination}", technology.root);
    workspace.publish_artifacts(&[(&destination, body.as_bytes())], &cancelled).map_err(|error| CliError::Message(error.to_string()))
}
