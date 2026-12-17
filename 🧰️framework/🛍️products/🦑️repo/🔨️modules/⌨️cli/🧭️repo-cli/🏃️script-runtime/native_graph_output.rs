//! 🖨️ Streams a completed native graph and reports the terminal output verdict.

use semio_framework_repo_library_build_graph::{public_catalogue, registered_default_tool};
use serde_json::Value;
use std::io::{self, BufWriter, Write};

/// 🧭️ The native destination after an admitted graph seal.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FreshRoute { Graph, Query }

/// 🛤️ Preserves the runtime, promotion and inherited capacity owners before native production.
pub(crate) fn fresh_route(owner: Option<&str>, args: &[String], environment: &dyn Fn(&str) -> Option<String>,
    selected_runtime: bool, promotion_requested: impl FnOnce() -> bool, has_tail: bool,
) -> Option<FreshRoute> {
    if selected_runtime || has_tail { return None; }
    let route = match owner? {
        "graph" => FreshRoute::Graph,
        "show" | "inputs" => FreshRoute::Query,
        _ => return None,
    };
    (!promotion_requested() && accepts(args, environment)).then_some(route)
}

/// 🚪 Admits the declared fresh query to the direct native graph stream.
fn accepts(args: &[String], environment: &dyn Fn(&str) -> Option<String>) -> bool {
    !reports_to_file(args)
        && matches!(public_catalogue::CapacityContext::from_environment(environment), Some(public_catalogue::CapacityContext::Direct))
        && public_catalogue::seals_first(args, environment, registered_default_tool())
}

/// 📄 Recognizes a named report before graph publication.
fn reports_to_file(args: &[String]) -> bool {
    args.iter().map(String::as_str).take_while(|word| *word != "--")
        .any(|word| matches!(word, "--file" | "-file") || word.starts_with("--file=") || word.starts_with("-file="))
}

struct Output<'a, W> {
    writer: W,
    cancelled: &'a dyn Fn() -> bool,
}

impl<W: Write> Write for Output<'_, W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if (self.cancelled)() { return Err(io::Error::other("Graph output cancelled")); }
        self.writer.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> { self.writer.flush() }
}

pub(super) fn json(writer: impl Write, graph: &Value, cancelled: &dyn Fn() -> bool) -> io::Result<()> {
    let mut buffer = BufWriter::with_capacity(64 * 1024, Output { writer, cancelled });
    serde_json::to_writer_pretty(&mut buffer, graph).map_err(io::Error::other)?;
    buffer.write_all(b"\n")?;
    buffer.flush()
}

pub(super) fn exit(result: io::Result<()>, cancelled: bool) -> i32 {
    if cancelled { return 130; }
    match result {
        Ok(()) => 0,
        Err(error) => { eprintln!("{error}"); 1 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_destinations_respect_the_original_owners() {
        let rows: Value = serde_json::from_str(include_str!("🧪️tests/graph-fresh-route.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let args = serde_json::from_value::<Vec<String>>(row["args"].clone()).unwrap();
            let env = |name: &str| row["environment"][name].as_str().map(str::to_owned);
            let route = fresh_route(row["owner"].as_str(), &args, &env, row["runtime"] == true, || row["promotion"] == true, row["tail"] == true);
            let route = route.map(|selected| match selected { FreshRoute::Graph => "graph", FreshRoute::Query => "query" });
            assert_eq!(route, row["route"].as_str(), "{row}");
        }
    }

    struct Closed;
    impl Write for Closed {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> { Err(io::Error::from(io::ErrorKind::BrokenPipe)) }
        fn flush(&mut self) -> io::Result<()> { Ok(()) }
    }

    #[test]
    fn graph_output_is_terminal_on_the_shared_cases() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/graph-output.json")).unwrap();
        for request in fixture["requests"].as_array().unwrap() {
            let args = serde_json::from_value::<Vec<String>>(request["args"].clone()).unwrap();
            let environment = |name: &str| request["environment"][name].as_str().map(str::to_owned);
            assert_eq!(accepts(&args, &environment), request["stream"].as_bool().unwrap(), "{request}");
        }
        for row in fixture["cases"].as_array().unwrap() {
            let mut actual = Vec::new();
            let cancelled = || row["cancel"] == true;
            let result = if row["fail"] == true { json(Closed, &fixture["graph"], &cancelled) }
                else { json(&mut actual, &fixture["graph"], &cancelled) };
            let expected = if row["code"] == 0 { fixture["text"].as_str().unwrap().as_bytes() } else { &[] };
            assert_eq!(actual, expected);
            assert_eq!(exit(result, cancelled()), row["code"].as_i64().unwrap() as i32);
        }
    }
}
