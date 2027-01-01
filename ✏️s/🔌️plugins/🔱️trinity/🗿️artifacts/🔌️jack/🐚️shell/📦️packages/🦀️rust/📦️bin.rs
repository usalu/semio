//! 🐚️ Jack query shell for trinity graphs: loads a scene document (`JackQueryGraphSnapshot` JSON: manifest id, nodes and edges inline) and answers Jack queries.

extern crate semio_os_kernel as store;
use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::ast::QueryResult;
use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::runner::run;
use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::memory::Graph;
use semio_framework_graph_manifest::PropertyValue;
use std::env;
use std::fs;
use std::io::{self, BufRead, Write};

//#region ⚠️ Errors
/// ⚠️ Trinity jack shell errors.
#[derive(Debug)]
enum TrinityJackShellError {
    ReadFixture { path: String, source: io::Error },
    Graph(semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::errors::TrinityRamError),
    Query(String),
    Io(io::Error),
    Usage,
}

impl std::fmt::Display for TrinityJackShellError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ReadFixture { path, source } => write!(formatter, "read {path}: {source}"),
            Self::Graph(error) => write!(formatter, "{error}"),
            Self::Query(message) => formatter.write_str(message),
            Self::Io(error) => write!(formatter, "{error}"),
            Self::Usage => formatter.write_str("usage: semio-s-artifact-trinity-jack-shell <snapshot.json> [query]\nAufruf: semio-s-artifact-trinity-jack-shell <snapshot.json> [Abfrage]"),
        }
    }
}

impl std::error::Error for TrinityJackShellError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::ReadFixture { source, .. } => Some(source),
            Self::Graph(error) => std::error::Error::source(error),
            Self::Io(error) => std::error::Error::source(error),
            Self::Query(_) | Self::Usage => None,
        }
    }
}

impl From<semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::errors::TrinityRamError> for TrinityJackShellError {
    fn from(error: semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::errors::TrinityRamError) -> Self {
        Self::Graph(error)
    }
}

impl From<io::Error> for TrinityJackShellError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
//#endregion ⚠️ Errors

fn main() {
    if let Err(err) = run_main() {
        eprintln!("semio_s_plugin_trinity_jack_shell: {err}");
        std::process::exit(1);
    }
}

fn run_main() -> Result<(), TrinityJackShellError> {
    let args: Vec<String> = env::args().collect();
    let Some(fixture_path) = args.get(1).map(String::as_str) else {
        return Err(TrinityJackShellError::Usage);
    };
    let text = fs::read_to_string(fixture_path).map_err(|source| TrinityJackShellError::ReadFixture { path: fixture_path.to_string(), source })?;
    let mut graph = Graph::load_scene_json(&text)?;
    println!("[TRACE] trinity jack shell loaded {} nodes, {} edges from {fixture_path}", graph.nodes.len(), graph.edges.len());
    if args.len() > 2 {
        let query = args[2..].join(" ");
        print_result(&run(&mut graph, &query).map_err(TrinityJackShellError::Query)?);
        return Ok(());
    }
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    writeln!(stdout, "jack> trinity graph loaded ({})", graph.name)?;
    for line in stdin.lock().lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.eq_ignore_ascii_case("exit") || trimmed.eq_ignore_ascii_case("quit") {
            break;
        }
        match run(&mut graph, trimmed) {
            Ok(result) => print_result(&result),
            Err(err) => writeln!(stdout, "error: {err}")?,
        }
    }
    Ok(())
}

fn print_result(result: &QueryResult) {
    if result.columns.is_empty() {
        println!("ok");
        return;
    }
    println!("{}", result.columns.join("\t"));
    for row in &result.rows {
        let cells: Vec<String> = row.iter().map(format_cell).collect();
        println!("{}", cells.join("\t"));
    }
}

fn format_cell(value: &PropertyValue) -> String {
    match value {
        PropertyValue::Null => "null".into(),
        PropertyValue::Bool(b) => b.to_string(),
        PropertyValue::Number(n) => n.to_string(),
        PropertyValue::String(text) | PropertyValue::Integer(text) => text.clone(),
        PropertyValue::Bytes(bytes) => format!("{bytes:02x?}"),
        PropertyValue::Ref(id) => format!("ref({id:?})"),
        PropertyValue::Array(a) => format!("[{}]", a.len()),
        PropertyValue::Object(o) => {
            let pairs: Vec<String> = o.iter().map(|(k, v)| format!("{k}={}", format_cell(v))).collect();
            format!("{{{}}}", pairs.join(", "))
        }
    }
}

#[cfg(test)]
#[path = "../../🧪️tests/🔬️bin-unit/🦀️.rs"]
mod tests;
