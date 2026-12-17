//! 📄️ Ordered JSON decoding for the declarations policy and native extractors.

#[path = "../ordered_json.rs"]
mod ordered;
use ordered::Value;

use super::{
    extract::{self, Row},
    matches_path, space, Allowance, CommandError, PathRule, Policy, ToolFamily,
};

/// 📚️ A parsed JSON document with object members in declaration order.
pub struct Document(Value);

/// 🚧️ Conditions that prevent returning a complete document extraction.
#[derive(Debug, PartialEq, Eq)]
pub enum DocumentError {
    InvalidPolicy(&'static str),
    InvalidJson,
    UnsupportedExtractor,
    Command(CommandError),
}

impl Document {
    /// 📥️ Parses strict JSON in a bounded document through the existing JSON decoder.
    pub fn parse(text: &str) -> Result<Self, DocumentError> {
        if text.len() > 8_000_000 {
            return Err(DocumentError::InvalidJson);
        }
        serde_json::from_str(text).map(Self).map_err(|_| DocumentError::InvalidJson)
    }
}

impl Value {
    fn at(&self, name: &'static str) -> Result<&Self, DocumentError> {
        self.object().and_then(|rows| rows.iter().find(|(key, _)| key == name).map(|(_, value)| value)).ok_or(DocumentError::InvalidPolicy(name))
    }

    fn object(&self) -> Option<&[(String, Value)]> {
        if let Self::Object(rows) = self {
            Some(rows)
        } else {
            None
        }
    }

    fn array(&self) -> Option<&[Value]> {
        if let Self::Array(values) = self {
            Some(values)
        } else {
            None
        }
    }

    fn string(&self) -> Option<&str> {
        if let Self::String(value) = self {
            Some(value)
        } else {
            None
        }
    }

    fn entries(&self, name: &'static str) -> Result<&[Self], DocumentError> {
        self.at(name)?.array().ok_or(DocumentError::InvalidPolicy(name))
    }

    fn text(&self, name: &'static str) -> Result<&str, DocumentError> {
        self.at(name)?.string().filter(|text| !text.is_empty()).ok_or(DocumentError::InvalidPolicy(name))
    }

    fn texts(&self, name: &'static str) -> Result<Vec<&str>, DocumentError> {
        strings(self.entries(name)?).ok_or(DocumentError::InvalidPolicy(name))
    }

    fn paths(&self, name: &'static str) -> Result<PathRule<'_>, DocumentError> {
        Ok(PathRule { id: self.text("id")?, patterns: self.texts(name)? })
    }
}

fn strings(values: &[Value]) -> Option<Vec<&str>> {
    values.iter().map(Value::string).collect()
}

enum Format<'a> {
    Shell(Vec<&'a str>),
    Dockerfile,
    Json(JsonRules<'a>),
    Cargo(Vec<&'a str>),
    Bazel(Vec<&'a str>),
    Yaml(Vec<&'a str>),
    Markdown{languages:Vec<&'a str>, inline_spans:bool},
    Unsupported,
}

/// ⚙️ The decoded law and its authored source formats.
pub struct Rules<'a> {
    pub policy: Policy<'a>,
    formats: Vec<(&'a str, Format<'a>)>,
    inline: extract::Inline<'a>,
}

impl<'a> Rules<'a> {
    /// 📖️ Decodes the authored command, path and extraction rules.
    pub fn decode(document: &'a Document) -> Result<Self, DocumentError> {
        let root = &document.0;
        if !matches!(root.at("version")?, Value::Unsigned(1)) {
            return Err(DocumentError::InvalidPolicy("version"));
        }
        let mut families = Vec::new();
        for (key, enforced) in [("enforced", true), ("observed", false)] {
            for family in root.entries(key)? {
                families.push(ToolFamily { id: family.text("id")?, commands: family.texts("commands")?, enforced });
            }
        }
        let mut wrapper_options = Vec::new();
        for (key, value) in root.at("wrapperValueOptions")?.object().ok_or(DocumentError::InvalidPolicy("wrapperValueOptions"))? {
            let options = value.array().and_then(strings).ok_or(DocumentError::InvalidPolicy("wrapperValueOptions"))?;
            wrapper_options.push((key.as_str(), options));
        }
        let repo_payloads = root.entries("payloadAfterDoubleDash")?.iter().map(|value| value.array().and_then(strings).filter(|words| !words.is_empty()).ok_or(DocumentError::InvalidPolicy("payloadAfterDoubleDash"))).collect::<Result<Vec<_>, DocumentError>>()?;
        let mut kinds = Vec::new();
        let mut formats = Vec::new();
        let source=root.entries("kinds")?;
        let inline=source.iter().find_map(|kind|kind.at("inline").ok()).ok_or(DocumentError::InvalidPolicy("inline"))?;
        let count=|key:&'static str|->Result<usize,DocumentError> { match inline.at(key)? {
            Value::Unsigned(number)=>usize::try_from(*number).map_err(|_| DocumentError::InvalidPolicy(key)),
            _=>Err(DocumentError::InvalidPolicy(key)),
        }};
        let inline=extract::Inline {
            verbs:inline.texts("verbs")?, modals:inline.texts("modals")?, negations:inline.texts("negations")?,
            verb_gap:count("verbGap")?, negation_window:count("negationWindow")?,
            repo_payload:matches!(inline.at("repoPayload")?,Value::Boolean(true)), prompts:root.texts("prompts")?,
        };
        for kind in source {
            let paths = kind.paths("files")?;
            let format = match kind.text("extractor")? {
                "script" => Format::Shell(kind.texts("commentPrefixes")?),
                "dockerfile" => Format::Dockerfile,
                "json" => Format::Json(JsonRules::decode(kind)?),
                "toml" => Format::Cargo(kind.texts("keys")?),
                "bazel" => Format::Bazel(kind.texts("keys")?),
                "yaml" => Format::Yaml(kind.texts("keys")?),
                "markdown" => Format::Markdown{languages:kind.texts("fenceLanguages")?,inline_spans:matches!(kind.at("inlineSpans"),Ok(Value::Boolean(true)))},
                _ => Format::Unsupported,
            };
            formats.push((paths.id, format));
            kinds.push(paths);
        }
        let exclusions = root.entries("exclude")?.iter().map(|row| row.paths("paths")).collect::<Result<Vec<_>, DocumentError>>()?;
        let allowances = root.entries("allow")?.iter().map(|row| Ok(Allowance { paths: row.paths("paths")?, tools: row.texts("tools")?, contexts: row.texts("contexts")? })).collect::<Result<Vec<_>, DocumentError>>()?;
        Ok(Self {
            policy: Policy {
                families,
                wrapper_options,
                repo_payloads,
                kinds,
                exclusions,
                allowances,
                wrappers: root.texts("wrappers")?,
                shells: root.texts("shells")?,
                shell_flags: root.texts("shellCommandFlags")?,
                separators: root.texts("separators")?,
            },
            formats, inline,
        })
    }

    /// 📜️ Extracts source rows for a supported format and refuses unsupported formats explicitly.
    pub fn extract(&self, path: &str, text: &str, cancelled: &dyn Fn() -> bool) -> Result<Vec<Row>, DocumentError> {
        if cancelled() {
            return Err(DocumentError::Command(CommandError::Cancelled));
        }
        if self.policy.excluded(path).is_some() {
            return Ok(Vec::new());
        }
        let Some(kind) = self.policy.kind(path) else {
            return Ok(Vec::new());
        };
        let Some((_, format)) = self.formats.iter().find(|(id, _)| *id == kind) else {
            return Err(DocumentError::UnsupportedExtractor);
        };
        match format {
            Format::Shell(comments) => extract::shell(path,text,comments,cancelled).map_err(DocumentError::Command),
            Format::Dockerfile => extract::dockerfile(text,&docker_argv,cancelled).map_err(DocumentError::Command),
            Format::Json(rules) => rules.extract(path,text,&self.inline,cancelled),
            Format::Cargo(keys) => extract::cargo_config(text,keys,cancelled).map_err(DocumentError::Command),
            Format::Bazel(keys) => extract::bazel(text,keys,cancelled).map_err(DocumentError::Command),
            Format::Yaml(keys) => extract::yaml(text,keys,&docker_argv,cancelled).map_err(DocumentError::Command),
            Format::Markdown{languages,inline_spans} => extract::markdown(text,languages,*inline_spans,&self.inline,cancelled).map_err(DocumentError::Command),
            Format::Unsupported => Err(DocumentError::UnsupportedExtractor),
        }
    }

    /// ⚖️ Applies the native extraction and declaration law to one known source file.
    pub fn scan(&self, path: &str, text: &str, cancelled: &dyn Fn() -> bool) -> Result<Vec<extract::Finding<'a>>, DocumentError> {
        let normalized = text.replace("\r\n", "\n");
        let rows = self.extract(path, &normalized, cancelled)?;
        extract::findings(&self.policy, path, &rows, cancelled).map_err(DocumentError::Command)
    }
}

fn docker_argv(text: &str) -> Option<String> {
    let values = Document::parse(text).ok()?;
    Some(strings(values.0.array()?)?.join(" "))
}

struct JsonRules<'a> {
    strings: Vec<&'a str>,
    spaced: Vec<&'a str>,
    argv: Vec<&'a str>,
    maps: Vec<&'a str>,
    prose_files: Vec<&'a str>,
    prose_keys: Vec<&'a str>,
}

impl<'a> JsonRules<'a> {
    fn decode(value: &'a Value) -> Result<Self, DocumentError> {
        Ok(Self { strings: value.texts("stringKeys")?, spaced: value.texts("spacedKeys")?, argv: value.texts("argvKeys")?, maps: value.texts("mapKeys")?, prose_files: value.texts("proseFiles")?, prose_keys:value.texts("proseKeys")? })
    }

    fn extract(&self, path: &str, text: &str, inline:&extract::Inline<'_>, cancelled: &dyn Fn() -> bool) -> Result<Vec<Row>, DocumentError> {
        let inline=self.prose_files.iter().any(|pattern|matches_path(pattern,path)).then_some(inline);
        let Ok(document) = Document::parse(text) else {
            return Ok(Vec::new());
        };
        let mut output = JsonRows { text, cursor: 0, line: 1, rows: Vec::new() };
        self.walk(&document.0, "", &mut output, inline, cancelled)?;
        Ok(output.rows)
    }

    fn walk(&self, value: &Value, key: &str, output: &mut JsonRows<'_>, inline:Option<&extract::Inline<'_>>, cancelled: &dyn Fn() -> bool) -> Result<(), DocumentError> {
        if cancelled() {
            return Err(DocumentError::Command(CommandError::Cancelled));
        }
        match value {
            Value::Array(values) => {
                if self.argv.contains(&key) && !values.is_empty() {
                    if let Some(words) = strings(values) {
                        output.push(words[0], words.join(" "), "json");
                        return Ok(());
                    }
                }
                for value in values {
                    self.walk(value, key, output, inline, cancelled)?;
                }
            }
            Value::Object(rows) => {
                for (key, value) in rows {
                    if let Some(members) = value.object().filter(|_| self.maps.contains(&key.as_str())) {
                        for (_, member) in members {
                            if cancelled() {
                                return Err(DocumentError::Command(CommandError::Cancelled));
                            }
                            if let Some(text) = member.string() {
                                output.push(text, text.to_owned(), "json");
                            }
                        }
                    } else {
                        self.walk(value, key, output, inline, cancelled)?;
                    }
                }
            }
            Value::String(value) if self.strings.contains(&key) || self.spaced.contains(&key) && value.trim_matches(space).contains(space) => {
                output.push(value, value.to_owned(), "json");
            }
            Value::String(value) if self.prose_keys.contains(&key) => {
                if let Some(inline)=inline {
                    for command in inline.commands(value,cancelled).map_err(DocumentError::Command)? {
                        output.push(value,command,"inline");
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }
}

struct JsonRows<'a> {
    text: &'a str,
    cursor: usize,
    line: usize,
    rows: Vec<Row>,
}

impl JsonRows<'_> {
    fn push(&mut self, value: &str, command: String, context:&'static str) {
        let needle = serde_json::to_string(value).expect("serializing a JSON string");
        if let Some(offset) = self.text[self.cursor..].find(&needle) {
            let next = self.cursor + offset + 1;
            self.line += self.text[self.cursor..next].bytes().filter(|&byte| byte == b'\n').count();
            self.cursor = next;
        }
        self.rows.push(Row { line: self.line, command, context });
    }
}
