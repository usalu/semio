//! 🔍️ Query projections of an admitted repository build graph.

#[path="🧩️assembly/🦀️.rs"]
pub(super) mod assembly;

#[path="📇️sealed/🦀️.rs"]
pub(super) mod sealed;

use serde_json::{value::RawValue, Value};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::io::{self, Write};

/// 🗂️ The four queries served by the repository graph commands.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Query<'a> {
    Graph,
    Projects,
    Project(&'a str),
    Targets,
}

/// 🚧️ An unavailable project and the facts the graph recorded about it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnavailableProject {
    pub root: String,
    pub project: Option<String>,
    pub source: String,
    pub sha256: String,
    pub reason: String,
    pub missing: Option<Vec<String>>,
}

/// 📤️ The selected graph or catalogue result.
#[derive(Debug)]
pub enum Answer<'a> {
    Graph(&'a str),
    Project(String),
    Names(Vec<String>),
}

/// 📋️ The graph result and the unavailable-project notices from the same view.
#[derive(Debug)]
pub struct Projection<'a> {
    pub result: Result<Answer<'a>, QueryError>,
    pub unavailable: Vec<UnavailableProject>,
}

/// 🚪️ Why the requested projection could not be served by its input view.
#[derive(Debug)]
pub enum QueryError {
    InvalidGraph,
    CompleteGraphRequired,
    MissingProjectName,
    UnknownProject(String),
    Unavailable(String),
}

type Fields<'a> = BTreeMap<String, &'a RawValue>;

fn fields(document: &str) -> Result<Fields<'_>, QueryError> {
    serde_json::from_str(document).map_err(|_| QueryError::InvalidGraph)
}

fn required<'a>(fields: &Fields<'a>, name: &str) -> Result<&'a str, QueryError> {
    fields.get(name).map(|field| field.get()).ok_or(QueryError::InvalidGraph)
}

fn read_unavailable(document: &str) -> Result<Vec<UnavailableProject>, QueryError> {
    let rows: Vec<Value> = serde_json::from_str(document).map_err(|_| QueryError::InvalidGraph)?;
    rows.into_iter().map(|row| {
        let text = |name: &str| row[name].as_str().filter(|value| !value.is_empty()).map(str::to_owned);
        let field = |name: &str| text(name).ok_or(QueryError::InvalidGraph);
        let project = row.get("project").map(|_| field("project")).transpose()?;
        let missing = row.get("missing").map(|value| {
            let items = value.as_array().filter(|items| !items.is_empty()).ok_or(QueryError::InvalidGraph)?;
            items.iter().map(|item| item.as_str().filter(|name| !name.is_empty()).map(str::to_owned).ok_or(QueryError::InvalidGraph)).collect()
        }).transpose()?;
        Ok(UnavailableProject { root: field("root")?, project, source: field("source")?, sha256: field("sha256")?, reason: field("reason")?, missing })
    }).collect()
}

fn sorted(mut names: Vec<String>) -> Vec<String> {
    names.sort_unstable_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    names
}

/// 📇️ Sorts and deduplicates the names projected from admitted catalogue records.
pub fn catalogue_names<'a>(names: impl IntoIterator<Item = &'a str>, cancelled: &dyn Fn() -> bool) -> Option<Vec<String>> {
    let mut unique = HashSet::new();
    for (index, name) in names.into_iter().enumerate() {
        if index % 256 == 0 && cancelled() { return None; }
        unique.insert(name);
    }
    if cancelled() { return None; }
    Some(sorted(unique.into_iter().map(str::to_owned).collect()))
}

/// 📏️ Conditions that prevent returning an admitted native rendering.
#[derive(Debug, Eq, PartialEq)]
pub enum RenderError {
    Cancelled,
    Limit,
    Invalid,
    Output,
}

pub(crate) struct JsonProjectionWriter<W> {
    output: W,
    stack: Vec<u8>,
    maximum_depth: usize,
    remaining: usize,
    quoted: bool,
    escaped: bool,
    pending_line: bool,
    started: bool,
    last: u8,
}

impl<W: Write> JsonProjectionWriter<W> {
    pub(crate) fn new(output: W, maximum_depth: usize, maximum_bytes: usize) -> Self {
        Self { output, stack: Vec::new(), maximum_depth, remaining: maximum_bytes,
            quoted: false, escaped: false, pending_line: false, started: false, last: 0 }
    }

    fn emit(&mut self, bytes: &[u8]) -> Result<(), RenderError> {
        self.remaining = self.remaining.checked_sub(bytes.len()).ok_or(RenderError::Limit)?;
        self.output.write_all(bytes).map_err(|_| RenderError::Output)
    }

    fn newline(&mut self) -> Result<(), RenderError> {
        self.emit(b"\n")?;
        self.pending_line = false;
        let mut spaces = self.stack.len() * 2;
        const SPACE: [u8; 64] = [b' '; 64];
        while spaces != 0 {
            let count = spaces.min(SPACE.len());
            self.emit(&SPACE[..count])?;
            spaces -= count;
        }
        Ok(())
    }

    pub(crate) fn complete(&self) -> bool {
        self.started && self.stack.is_empty()
    }

    pub(crate) fn feed(&mut self, bytes: &[u8], cancelled: &dyn Fn() -> bool) -> Result<(), RenderError> {
        for block in bytes.chunks(4096) {
            if cancelled() { return Err(RenderError::Cancelled); }
            let mut remaining = block;
            while let Some((&byte, rest)) = remaining.split_first() {
                if self.quoted {
                    let close = remaining.iter().position(|&value| {
                        if self.escaped { self.escaped = false; return false; }
                        self.escaped = value == b'\\';
                        value == b'"'
                    });
                    let consumed = close.map_or(remaining.len(), |index| index + 1);
                    self.emit(&remaining[..consumed])?;
                    remaining = &remaining[consumed..];
                    if close.is_some() { self.quoted = false; self.last = b'"'; }
                    continue;
                }
                remaining = rest;
                if byte.is_ascii_whitespace() { continue; }
                if self.complete() || !self.started && byte != b'{' { return Err(RenderError::Invalid); }
                self.started = true;
                if matches!(byte, b'}' | b']') {
                    if self.stack.pop() != Some(byte) || self.last == b',' { return Err(RenderError::Invalid); }
                    if !matches!(self.last, b'{' | b'[') { self.newline()?; }
                    self.pending_line = false;
                    self.emit(&[byte])?;
                } else {
                    if self.pending_line { self.newline()?; }
                    self.emit(&[byte])?;
                    match byte {
                        b'{' | b'[' => {
                            if self.stack.len() >= self.maximum_depth { return Err(RenderError::Limit); }
                            self.stack.push(if byte == b'{' { b'}' } else { b']' });
                            self.pending_line = true;
                        }
                        b',' => { self.pending_line = true; }
                        b':' => self.emit(b" ")?,
                        b'"' => { self.quoted = true; }
                        _ => {}
                    }
                }
                self.last = byte;
            }
        }
        Ok(())
    }

    pub(crate) fn finish(self, cancelled: &dyn Fn() -> bool) -> Result<W, RenderError> {
        if cancelled() { return Err(RenderError::Cancelled); }
        if !self.complete() || self.quoted { return Err(RenderError::Invalid); }
        Ok(self.output)
    }
}

/// 📝️ Formats the admitted compact project record in its own field order.
pub fn write_project(source: &RawValue, limit: usize, cancelled: &dyn Fn() -> bool) -> Result<String, RenderError> {
    let mut writer = JsonProjectionWriter::new(Vec::new(), 128, limit);
    writer.feed(source.get().as_bytes(), cancelled)?;
    let document = writer.finish(cancelled)?;
    String::from_utf8(document).map_err(|_| RenderError::Invalid)
}

fn answer<'a>(document: &'a str, graph: &Fields<'a>, query: Query<'_>, unavailable: &[UnavailableProject]) -> Result<Answer<'a>, QueryError> {
    let lean = graph.get("lean").is_some_and(|field| field.get() == "true");
    if lean && matches!(query, Query::Graph | Query::Project(_)) { return Err(QueryError::CompleteGraphRequired); }
    let projects = required(graph, "projects")?;
    if matches!(query, Query::Graph) {
        return projects.starts_with('{').then_some(Answer::Graph(document)).ok_or(QueryError::InvalidGraph);
    }
    let projects = fields(projects)?;
    match query {
        Query::Graph => unreachable!(),
        Query::Projects => Ok(Answer::Names(sorted(projects.into_keys().collect()))),
        Query::Project("") => Err(QueryError::MissingProjectName),
        Query::Project(name) => {
            if let Some(project) = projects.get(name) {
                let json = write_project(project, usize::MAX, &|| false).map_err(|_| QueryError::InvalidGraph)?;
                Ok(Answer::Project(json))
            } else if unavailable.iter().any(|entry| entry.project.as_deref() == Some(name)) {
                Err(QueryError::Unavailable(name.to_owned()))
            } else {
                Err(QueryError::UnknownProject(name.to_owned()))
            }
        }
        Query::Targets => {
            let mut names = BTreeSet::new();
            for project in projects.values() {
                names.extend(fields(required(&fields(project.get())?, "targets")?)?.into_keys());
            }
            Ok(Answer::Names(sorted(names.into_iter().collect())))
        }
    }
}

/// 📥️ Projects JSON already admitted by the build graph reader that owns the generation.
pub fn project<'a>(document: &'a str, query: Query<'_>) -> Result<Projection<'a>, QueryError> {
    let graph = fields(document)?;
    if required(&graph, "version")? != "1" || !required(&graph, "dependencies")?.starts_with('[') { return Err(QueryError::InvalidGraph); }
    let unavailable = graph.get("unavailable").map(|field| read_unavailable(field.get())).transpose()?.unwrap_or_default();
    let result = answer(document, &graph, query, &unavailable);
    Ok(Projection { result, unavailable })
}

impl Answer<'_> {
    /// 📜️ Writes one command result in the command's JSON or list form.
    pub fn write(&self, mut output: impl Write, json: bool) -> io::Result<()> {
        match self {
            Self::Graph(document) => output.write_all(document.trim_end().as_bytes())?,
            Self::Project(document) => output.write_all(document.as_bytes())?,
            Self::Names(names) if json => serde_json::to_writer_pretty(&mut output, names)?,
            Self::Names(names) => output.write_all(names.join("\n").as_bytes())?,
        }
        output.write_all(b"\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(projection: Projection<'_>, json: bool) -> String {
        let mut bytes = Vec::new();
        projection.result.unwrap().write(&mut bytes, json).unwrap();
        String::from_utf8(bytes).unwrap()
    }

    #[test]
    fn long_quoted_values_use_bounded_writes() {
        #[derive(Default)]
        struct Sink { bytes: Vec<u8>, writes: usize }
        impl Write for Sink {
            fn write(&mut self, data: &[u8]) -> io::Result<usize> {
                self.writes += 1;
                self.bytes.write(data)
            }
            fn flush(&mut self) -> io::Result<()> { Ok(()) }
        }
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        let row = &fixture["quotedRun"];
        let token = row["token"].as_str().unwrap().repeat(row["repeat"].as_u64().unwrap() as usize);
        let document = serde_json::json!({"value": token});
        let compact = serde_json::to_vec(&document).unwrap();
        let pretty = serde_json::to_vec_pretty(&document).unwrap();
        let mut writer = JsonProjectionWriter::new(Sink::default(), 8, pretty.len());
        for frame in compact.chunks(row["inputChunk"].as_u64().unwrap() as usize) {
            writer.feed(frame, &|| false).unwrap();
        }
        let result = writer.finish(&|| false).unwrap();
        assert_eq!(result.bytes, pretty);
        assert!(result.writes <= row["maximumWrites"].as_u64().unwrap() as usize, "{} sink writes", result.writes);
    }

    #[test]
    fn native_stream_preserves_unicode_and_escapes_across_input_frames() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        let vector = &fixture["renderProject"];
        let input = vector["document"].as_str().unwrap().as_bytes();
        let expected = vector["pretty"].as_str().unwrap();
        for width in [1, 2, 7] {
            let mut writer = JsonProjectionWriter::new(Vec::new(), 128, expected.len());
            for chunk in input.chunks(width) {
                writer.feed(chunk, &|| false).unwrap();
            }
            assert_eq!(writer.finish(&|| false).unwrap(), expected.as_bytes());
        }
        let mut writer = JsonProjectionWriter::new(Vec::new(), 128, expected.len());
        writer.feed(&input[..input.len()-1], &|| false).unwrap();
        assert_eq!(writer.finish(&|| false), Err(RenderError::Invalid));
    }

    #[test]
    fn native_owner_keeps_field_order_and_bounded_rendering() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        let vector = &fixture["renderProject"];
        let source: &RawValue = serde_json::from_str(vector["document"].as_str().unwrap()).unwrap();
        let expected = vector["pretty"].as_str().unwrap();
        assert_eq!(write_project(source, expected.len(), &|| false).unwrap(), expected);
        assert_eq!(write_project(source, expected.len() - 1, &|| false), Err(RenderError::Limit));
        assert_eq!(write_project(source, expected.len(), &|| true), Err(RenderError::Cancelled));
    }

    #[test]
    fn native_catalogue_matches_neutral_utf16_vectors_and_honors_cancellation() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        let catalogue = &fixture["catalogue"];
        let rows = || catalogue["rows"].as_array().unwrap().iter().flat_map(|row| row.as_array().unwrap()).map(|name| name.as_str().unwrap());
        let names = catalogue_names(rows(), &|| false).unwrap();
        assert_eq!(serde_json::to_value(names).unwrap(), catalogue["names"]);
        assert!(catalogue_names(rows(), &|| true).is_none());
    }

    #[test]
    fn projects_the_neutral_fixture_as_graph_project_and_lists() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        let graph = serde_json::to_string_pretty(&fixture["graph"]).unwrap();
        let whole = project(&graph, Query::Graph).unwrap();
        assert_eq!(whole.unavailable[0].project.as_deref(), fixture["withheld"].as_str());
        assert_eq!(write(whole, true), format!("{graph}\n"));
        let name = fixture["project"].as_str().unwrap();
        let actual: Value = serde_json::from_str(&write(project(&graph, Query::Project(name)).unwrap(), false)).unwrap();
        assert_eq!(actual, fixture["graph"]["projects"][name]);
        for (query, expected) in [(Query::Projects, &fixture["projects"]), (Query::Targets, &fixture["targets"])] {
            let actual: Value = serde_json::from_str(&write(project(&graph, query).unwrap(), true)).unwrap();
            assert_eq!(&actual, expected);
            let expected = expected.as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect::<Vec<_>>().join("\n");
            assert_eq!(write(project(&graph, query).unwrap(), false), format!("{expected}\n"));
        }
        let withheld = fixture["withheld"].as_str().unwrap();
        assert!(matches!(project(&graph, Query::Project(withheld)).unwrap().result, Err(QueryError::Unavailable(name)) if name == withheld));
        let unknown = fixture["unknown"].as_str().unwrap();
        assert!(matches!(project(&graph, Query::Project(unknown)).unwrap().result, Err(QueryError::UnknownProject(name)) if name == unknown));
    }

    #[test]
    fn a_lean_catalogue_answers_names_and_requires_a_complete_view_for_graph_or_project() {
        let graph = r#"{"version":1,"lean":true,"projects":{"a":{"name":"a","root":"pkg/a","targets":{"test":{}}}},"dependencies":[]}"#;
        assert_eq!(write(project(graph, Query::Targets).unwrap(), false), "test\n");
        for query in [Query::Graph, Query::Project("a")] {
            assert!(matches!(project(graph, query).unwrap().result, Err(QueryError::CompleteGraphRequired)));
        }
        assert!(matches!(project(r#"{"version":2,"projects":{},"dependencies":[]}"#, Query::Graph), Err(QueryError::InvalidGraph)));
    }
}
