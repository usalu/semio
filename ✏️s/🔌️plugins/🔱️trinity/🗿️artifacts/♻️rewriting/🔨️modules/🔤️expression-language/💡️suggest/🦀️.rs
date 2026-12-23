//! 💡️ Completion at a cursor, asking the parser itself what may follow.
use crate::lexer::{self, content, Class, Lexeme};
use crate::parser::{bounded, Expects, Parser, BINARY, COMPARISON, DEGREE, FUNCTIONS};
use crate::printer::name;

/// 🔌️ A port of a node variable with the properties it carries beside `id`, `kind` and `direction`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Port {
    pub name: String,
    pub properties: Vec<String>,
}

/// 🔲️ A variable of the rule; `edge` variables have no degree and no ports.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Variable {
    pub name: String,
    pub kind: Option<String>,
    pub edge: bool,
    pub properties: Vec<String>,
    pub ports: Vec<Port>,
}

/// 🎚️ A parameter of the rule.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parameter {
    pub name: String,
    pub kind: Option<String>,
}

/// 🔭️ What an expression may refer to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scope {
    pub variables: Vec<Variable>,
    pub parameters: Vec<Parameter>,
}

/// 🗂️ What a suggestion stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SuggestionKind {
    Variable,
    Property,
    Parameter,
    Function,
    Keyword,
    Operator,
}

/// 🎁️ One completion: write `insert` over the bytes `start..end`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suggestion {
    pub kind: SuggestionKind,
    pub label: String,
    pub insert: String,
    pub start: usize,
    pub end: usize,
    pub detail: Option<String>,
}

struct Found {
    typed: String,
    start: usize,
    end: usize,
    list: Vec<Suggestion>,
}

impl Found {
    fn add(&mut self, kind: SuggestionKind, label: &str, insert: String, detail: Option<&String>) {
        if label.to_lowercase().starts_with(&self.typed) {
            self.list.push(Suggestion { kind, label: label.to_string(), insert, start: self.start, end: self.end, detail: detail.cloned() });
        }
    }
}

const PORT_PROPERTIES: [&str; 3] = ["id", "kind", "direction"];

fn parameters(found: &mut Found, scope: &Scope) {
    for parameter in &scope.parameters {
        found.add(SuggestionKind::Parameter, &parameter.name, format!("${}", name(&parameter.name, false)), parameter.kind.as_ref());
    }
}

fn partial(class: Class) -> bool {
    matches!(class, Class::Word | Class::Quoted | Class::Parameter)
}

/// 🔮️ The completions at a byte offset, filtered by what is already typed of the word there.
pub fn suggest(text: &str, offset: usize, scope: &Scope) -> Vec<Suggestion> {
    let Ok(lexemes) = bounded(text) else { return Vec::new() };
    let mut offset = offset.min(text.len());
    while !text.is_char_boundary(offset) {
        offset -= 1;
    }
    let before = lexemes.iter().take_while(|lexeme| lexeme.end < offset || (lexeme.end == offset && !partial(lexeme.class))).count();
    let current: Option<Lexeme> = lexemes.get(before).copied().filter(|lexeme| lexeme.start < offset);
    let open_text = |lexeme: &Lexeme| lexeme.class == Class::Text && lexeme.defect.is_some();
    if current.is_some_and(|lexeme| !partial(lexeme.class)) || lexemes[..before].last().is_some_and(|last| last.end == offset && open_text(last)) {
        return Vec::new();
    }
    let written = current.map_or("", |lexeme| &text[lexeme.start..offset]);
    let mut found = Found { typed: content(written).to_lowercase(), start: current.map_or(offset, |lexeme| lexeme.start), end: current.map_or(offset, |lexeme| lexeme.end), list: Vec::new() };
    if current.is_some_and(|lexeme| lexeme.class == Class::Parameter) {
        parameters(&mut found, scope);
        return found.list;
    }
    let spelled = |lexeme: &Lexeme| &text[lexeme.start..lexeme.end];
    let dot = |lexeme: &Lexeme| lexeme.class == Class::Symbol(".");
    let named = |lexeme: &Lexeme| matches!(lexeme.class, Class::Word | Class::Quoted);
    let variables_named = |lexeme: &Lexeme| {
        let owner = content(spelled(lexeme));
        scope.variables.iter().filter(move |variable| variable.name == owner)
    };
    match &lexemes[..before] {
        [.., owner, first, port, second] if dot(first) && dot(second) && named(owner) && named(port) => {
            let port = content(spelled(port));
            for variable in variables_named(owner).filter(|variable| !variable.edge) {
                let held = variable.ports.iter().find(|candidate| candidate.name == port);
                for property in PORT_PROPERTIES.iter().copied().chain(held.into_iter().flat_map(|held| held.properties.iter().map(String::as_str))) {
                    found.add(SuggestionKind::Property, property, name(property, false), None);
                }
            }
            return found.list;
        }
        [.., owner, last] if dot(last) && named(owner) => {
            for variable in variables_named(owner) {
                for property in &variable.properties {
                    found.add(SuggestionKind::Property, property, name(property, false), variable.kind.as_ref());
                }
                for port in &variable.ports {
                    found.add(SuggestionKind::Property, &port.name, format!("{}.", name(&port.name, false)), variable.kind.as_ref());
                }
            }
            return found.list;
        }
        _ => {}
    }
    let mut parser = Parser::new(text);
    if lexemes[..before].iter().any(|lexeme| parser.feed(*lexeme).is_err()) {
        return Vec::new();
    }
    let followed = lexer::next(text, found.end).is_some_and(|next| next.class == Class::Symbol("."));
    let variables = |found: &mut Found, nodes_only: bool, dot: bool| {
        for variable in scope.variables.iter().filter(|variable| !(nodes_only && variable.edge)) {
            let dot = if dot && !followed { "." } else { "" };
            found.add(SuggestionKind::Variable, &variable.name, format!("{}{dot}", name(&variable.name, true)), variable.kind.as_ref());
        }
    };
    match parser.expects() {
        Expects::Operand => {
            variables(&mut found, false, true);
            parameters(&mut found, scope);
            for function in std::iter::once(DEGREE).chain(FUNCTIONS.iter().map(|entry| entry.0)) {
                found.add(SuggestionKind::Function, function, format!("{function}("), None);
            }
            for word in ["true", "false", "null", "not"].into_iter().filter(|word| *word != "not" || parser.allows_not()) {
                found.add(SuggestionKind::Keyword, word, word.to_string(), None);
            }
        }
        Expects::Variable => variables(&mut found, true, false),
        Expects::List => found.add(SuggestionKind::Operator, "[", "[".to_string(), None),
        Expects::Operator => {
            let glued = text[..found.start].chars().next_back().is_some_and(|last| !last.is_whitespace());
            for (word, _) in BINARY.iter().map(|entry| (entry.0, entry.2)).chain([("in", COMPARISON)]).filter(|entry| parser.allows(entry.1)) {
                let kind = if lexer::keyword(word) { SuggestionKind::Keyword } else { SuggestionKind::Operator };
                found.add(kind, word, format!("{}{word}", if glued { " " } else { "" }), None);
            }
        }
        Expects::Other => {}
    }
    found.list
}
