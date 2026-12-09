//! 🏷️ Package source classification: decides whether a source file inside a package boundary is glue (declaration, registration, bootstrap,
//! thin delegation, tool metadata) or authored implementation. A faithful port of the TypeScript twin; the regular expressions are the
//! original literals run by the JavaScript-compatible engine, offsets are byte offsets of the same strings.
//! @see 🏷️package-source-classification/🟦️.ts
//! @see ../🔡️js-regex/🦀️.rs

use semio_framework_repo_ecma_command_routes::command_router_module;
use semio_framework_repo_js_regex::Regex;
use serde_json::Value;
use std::sync::OnceLock;

macro_rules! re {
    ($pattern:expr, $flags:expr) => {{
        static CELL: OnceLock<Regex> = OnceLock::new();
        CELL.get_or_init(|| Regex::new($pattern, $flags).expect("static regular expression"))
    }};
}

/// 🎭️ The role a package source file plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role { Declaration, Registration, Bootstrap, ThinDelegation, ToolMetadata, Implementation, Unresolved }

impl Role {
    /// 🏷️ The identifier the taxonomy and the messages use.
    pub fn as_str(self) -> &'static str {
        match self { Role::Declaration => "declaration", Role::Registration => "registration", Role::Bootstrap => "bootstrap", Role::ThinDelegation => "thin-delegation", Role::ToolMetadata => "tool-metadata", Role::Implementation => "implementation", Role::Unresolved => "unresolved" }
    }
}

/// ⚖️ A role with the evidence that justified it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision { pub role: Role, pub evidence: String }

fn decide(role: Role, evidence: &str) -> Decision { Decision { role, evidence: evidence.to_owned() } }

/// 📚️ One declared package glue grammar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grammar { pub analyzer: String, pub allowed_roles: Vec<String>, pub max_delegation_statements: usize }

impl Grammar {
    /// 📥️ Reads a `packageGlueGrammar` row.
    pub fn from_value(row: &Value) -> Option<Grammar> {
        Some(Grammar { analyzer: row["analyzer"].as_str()?.to_owned(), allowed_roles: row["allowedRoles"].as_array()?.iter().filter_map(|role| role.as_str().map(str::to_owned)).collect(), max_delegation_statements: row["maxDelegationStatements"].as_f64()? as usize })
    }
}

/// 💊️ One declared source disposition: which validator judges a fixed or configurable entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disposition { pub validator: String, pub grammar_id: Option<String> }

impl Disposition {
    /// 📥️ Reads a `packageSourceDispositions` row.
    pub fn from_value(row: &Value) -> Option<Disposition> { Some(Disposition { validator: row["validator"].as_str()?.to_owned(), grammar_id: row["grammarId"].as_str().map(str::to_owned) }) }
}

fn is_space(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

fn trim(text: &str) -> &str { text.trim_matches(is_space) }

fn blank(text: impl Iterator<Item = char>) -> String { text.map(|c| if c == '\r' || c == '\n' { c } else { ' ' }).collect() }

fn structural_source(content: &str, analyzer: &str) -> (String, bool) {
    let chars: Vec<char> = content.chars().collect();
    let total = chars.len();
    let (mut source, mut index, mut balanced) = (String::new(), 0usize, true);
    let find = |from: usize, needle: &[char]| -> Option<usize> { (from..total).find(|at| chars[*at..].starts_with(needle)) };
    while index < total {
        let (ch, next) = (chars[index], chars.get(index + 1).copied());
        if ch == '/' && next == Some('/') {
            let stop = find(index + 2, &['\n']).unwrap_or(total);
            source.push_str(&blank(chars[index..stop].iter().copied()));
            index = stop;
            continue;
        }
        if ch == '/' && next == Some('*') {
            let end = find(index + 2, &['*', '/']);
            let stop = end.map_or(total, |at| at + 2);
            if end.is_none() { balanced = false; }
            source.push_str(&blank(chars[index..stop].iter().copied()));
            index = stop;
            continue;
        }
        if ch == '#' && index == 0 && next == Some('!') && chars.get(index + 2) != Some(&'[') {
            let stop = find(index + 2, &['\n']).unwrap_or(total);
            source.push_str(&blank(chars[index..stop].iter().copied()));
            index = stop;
            continue;
        }
        if ch == '#' && analyzer == "python" && (index == 0 || chars[index - 1] == '\n') {
            let stop = find(index + 1, &['\n']).unwrap_or(total);
            source.push_str(&blank(chars[index..stop].iter().copied()));
            index = stop;
            continue;
        }
        if ch == '\'' && analyzer == "rust" {
            let length = chars.get(index + 1).filter(|c| c.is_ascii_alphabetic() || **c == '_').map(|_| 1 + chars[index + 2..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == '_').count());
            if let Some(length) = length.filter(|length| chars.get(index + 1 + length) != Some(&'\'')) {
                source.extend(&chars[index..index + 1 + length]);
                index += 1 + length;
                continue;
            }
        }
        if ch == '"' || ch == '\'' || ch == '`' {
            let raw = ch == '`' && analyzer == "go";
            let (mut end, mut escaped) = (index + 1, false);
            while end < total {
                let value = chars[end];
                if !escaped && value == ch { end += 1; break; }
                escaped = !raw && !escaped && value == '\\';
                if value != '\\' { escaped = false; }
                end += 1;
            }
            if chars[end - 1] != ch { balanced = false; }
            source.push(ch);
            source.push_str(&blank(chars[index + 1..(end - 1).max(index + 1)].iter().copied()));
            if chars[end - 1] == ch { source.push(ch); }
            index = end;
            continue;
        }
        source.push(ch);
        index += 1;
    }
    let mut stack: Vec<char> = Vec::new();
    for ch in source.chars() {
        match ch {
            '(' | '[' | '{' => stack.push(ch),
            ')' | ']' | '}' => { let open = match ch { ')' => '(', ']' => '[', _ => '{' }; if stack.pop() != Some(open) { balanced = false; } }
            _ => {}
        }
    }
    let ok = balanced && stack.is_empty();
    (source, ok)
}

struct Function { name: String, body: String, start: usize, end: usize }

fn function_bodies(source: &str, opener: &Regex) -> Vec<Function> {
    let mut rows = Vec::new();
    for found in opener.find_iter(source) {
        let brace = found.start + found.text(source).rfind('{').unwrap_or(0);
        let (mut depth, mut end) = (1i64, brace + 1);
        let bytes = source.as_bytes();
        while end < bytes.len() && depth > 0 {
            match bytes[end] { b'{' => depth += 1, b'}' => depth -= 1, _ => {} }
            end += 1;
        }
        if depth == 0 { rows.push(Function { name: found.group(source, 1).or_else(|| found.group(source, 2)).unwrap_or_default().to_owned(), body: source[brace + 1..end - 1].to_owned(), start: found.start, end }); }
    }
    rows
}

fn without_ranges(source: &str, ranges: &[Function]) -> String {
    source.char_indices().map(|(at, c)| if c != '\n' && ranges.iter().any(|range| at >= range.start && at < range.end) { ' ' } else { c }).collect()
}

fn statements(body: &str) -> Vec<String> {
    let (mut rows, mut start, mut depth) = (Vec::new(), 0usize, 0i64);
    let bytes = body.as_bytes();
    for (index, byte) in bytes.iter().enumerate() {
        match byte {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b';' | b'\n' if depth == 0 => {
                if *byte == b'\n' && body[start..index].trim_end_matches(is_space).ends_with("=>") { continue; }
                let row = trim(&body[start..index]);
                if !row.is_empty() { rows.push(row.to_owned()); }
                start = index + 1;
            }
            _ => {}
        }
    }
    let row = trim(&body[start..]);
    if !row.is_empty() { rows.push(row.to_owned()); }
    rows
}

fn ecma_imported_bindings(source: &str) -> Vec<String> {
    let mut bindings: Vec<String> = Vec::new();
    for found in re!(r#"\bimport\s+(?:type\s+)?([^;\n]+?)\s+from\s+["']"#, "u").find_iter(source) {
        let clause = re!(r"^\*\s+as\s+", "u").replace_first(found.group(source, 1).unwrap_or_default(), &mut |_| String::new()).replace(['{', '}'], "");
        for part in clause.split(',') {
            let pieces = re!(r"\s+as\s+", "u").split(trim(part));
            let Some(name) = pieces.last().filter(|name| !name.is_empty()) else { continue };
            if re!(r"^[A-Za-z_$][\w$]*$", "u").is_match(name) && !bindings.contains(name) { bindings.push(name.clone()); }
        }
    }
    bindings
}

fn ecma_call_root(expression: &str) -> Option<String> {
    let found = re!(r"^(?:return\s+)?(?:await\s+)?(?:new\s+)?([A-Za-z_$][\w$]*)(?:\??\.[A-Za-z_$][\w$]*)*\s*\(", "u").find_at(trim(expression), 0)?;
    found.group(trim(expression), 1).map(str::to_owned)
}

fn ecma_delegated_body(body: &str, imports: &[String], max: usize) -> bool {
    let rows = statements(body);
    if rows.is_empty() || rows.len() > max || re!(r"\b(?:if|for|while|switch|try|throw|const|let|var|class|function)\b|(?<![=!<>])=(?!=|>)", "u").is_match(body) { return false; }
    rows.iter().all(|row| {
        if let Some(found) = re!(r"^(?:return\s+)?<([A-Z][\w$]*)\b[\s\S]*\/?\s*>$", "u").find_at(row, 0) { return imports.iter().any(|name| name == found.group(row, 1).unwrap_or_default()); }
        match ecma_call_root(row) { Some(root) => imports.contains(&root) && !re!(r"[+*/%]|\s-\s", "u").is_match(row), None => false }
    })
}

fn ecma_common_js_reexport(row: &str) -> bool {
    re!(r#"^(?:module\.exports\s*=\s*|Object\.assign\(\s*module\.exports\s*,\s*)require\(\s*(["'`])[^"'`]*\1\s*\)\s*\)?$"#, "u").is_match(trim(row))
}

fn ecma_data_module(source: &str) -> bool {
    let functions = function_bodies(source, re!(r"\b(?:export\s+)?(?:default\s+)?(?:async\s+)?function\s+([A-Za-z_$][\w$]*)[^{}]*\{", "gu"));
    if !functions.is_empty() || !re!(r"\bexport\s+default\b", "u").is_match(source) || re!(r"\b(?:class|namespace|enum|if|for|while|switch|try|throw)\b|=>|\bexport\s+(?:const|let|var)\b", "u").is_match(source) { return false; }
    let rows = statements(source);
    !rows.is_empty() && rows.iter().all(|row| re!(r"^(?:import\b|export\s+(?:type\b|interface\b|\*|\{|default\b)|(?:export\s+)?(?:const|let)\s+[A-Za-z_$][\w$]*(?:\s*:[^=]+)?\s*=)", "su").is_match(row))
}

fn remove_all(text: &str, pattern: &Regex) -> String { pattern.replace_all(text, &mut |_| String::new()) }

fn classify_ecma(content: &str, grammar: &Grammar) -> Decision {
    let (structural, balanced) = structural_source(content, &grammar.analyzer);
    let source = trim(&structural);
    if re!(r"\b(?:class|namespace|enum)\b", "u").is_match(source) { return decide(Role::Implementation, "runtime type or namespace declaration"); }
    let reduced = remove_all(source, re!(r"\b(?:export|import)\s*(?:type\s*)?\{[^}]*\}", "gu"));
    if re!(r"\b(?:export\s+)?(?:declare\s+)?(?:interface|type)\s+[A-Za-z_$][\w$]*", "u").is_match(&reduced) { return decide(Role::Implementation, "domain type declaration is owned inside the package"); }
    if !balanced { return decide(Role::Unresolved, "unbalanced lexical structure"); }
    if source.is_empty() { return decide(Role::Declaration, "trivia-only module"); }
    let imports = ecma_imported_bindings(content);
    let functions = function_bodies(source, re!(r"\b(?:export\s+)?(?:default\s+)?(?:async\s+)?function\s+([A-Za-z_$][\w$]*)[^{}]*\{|\b(?:export\s+)?(?:const|let)\s+([A-Za-z_$][\w$]*)[^=;]*=\s*(?:async\s*)?\([^)]*\)\s*=>\s*\{", "gu"));
    if functions.iter().any(|row| !ecma_delegated_body(&row.body, &imports, grammar.max_delegation_statements)) { return decide(Role::Implementation, "function body performs non-delegating work"); }
    let mut rest = without_ranges(source, &functions);
    for pattern in [
        re!(r#"\bimport\s*[\s\S]*?\s*from\s*["'][\s\S]*?["'](?:\s*with\s*\{[^{}]*\})?\s*;?"#, "gu"),
        re!(r#"\bimport\s*["'][\s\S]*?["'](?:\s*with\s*\{[^{}]*\})?\s*;?"#, "gu"),
        re!(r#"\bexport\s*(?:type(?:\s+|(?=\{))[^;]+|\*\s*(?:as\s+[A-Za-z_$][\w$]*\s+)?from\s*["'][\s\S]*?["'](?:\s*with\s*\{[^{}]*\})?|\{[^}]*\}(?:\s*from\s*["'][\s\S]*?["'](?:\s*with\s*\{[^{}]*\})?)?)\s*;?"#, "gu"),
        re!(r"\b(?:export\s+)?(?:declare\s+)?type\s+[A-Za-z_$][\w$]*[\s\S]*?;", "gu"),
        re!(r"\b(?:export\s+)?(?:declare\s+)?interface\s+[A-Za-z_$][\w$]*[^{}]*\{[^{}]*\}\s*;?", "gu"),
    ] { rest = remove_all(&rest, pattern); }
    let rest = trim(&rest).to_owned();
    if rest.is_empty() { return if functions.is_empty() { decide(Role::Declaration, "import, export, or type wiring only") } else { decide(Role::ThinDelegation, "functions only forward to imported owners") }; }
    if ecma_data_module(source) { return decide(Role::ThinDelegation, "data-only default export module"); }
    let defaulted = re!(r"^export\s+default\s+", "gmu").replace_all(&rest, &mut |_| String::new());
    let rows = statements(&defaulted);
    if !rows.is_empty() && rows.len() <= grammar.max_delegation_statements && rows.iter().all(|row| {
        if re!(r"^[A-Za-z_$][\w$]*$", "u").is_match(row) || ecma_common_js_reexport(row) { return true; }
        ecma_call_root(row).is_some_and(|root| imports.contains(&root) && !re!(r"[+*/%]|\s-\s", "u").is_match(row))
    }) {
        let registration = rows.iter().any(|row| re!(r"^(?:await\s+)?(?:register|mount|provide|bind)[A-Za-z_$]*\s*\(", "iu").is_match(row));
        return if registration { decide(Role::Registration, "registration calls only") } else { decide(Role::ThinDelegation, "top-level delegation to imported owners") };
    }
    if re!(r"\b(?:function|const|let|var)\b|=>|(?<![=!<>])=(?!=|>)", "u").is_match(&rest) { return decide(Role::Implementation, "runtime declaration or computation remains"); }
    decide(Role::Unresolved, "unsupported ECMAScript package form")
}

fn rust_delegated(body: &str, grammar: &Grammar) -> bool {
    let rows = statements(body);
    !rows.is_empty() && rows.len() <= grammar.max_delegation_statements && rows.iter().all(|row| re!(r"^(?:return\s+)?(?:[A-Za-z_]\w*::)*[A-Za-z_]\w*!?\s*[({][\s\S]*[)}]$", "u").is_match(row) && !re!(r"\b(?:let|if|for|while|match|loop|unsafe)\b|[+*/%]|\s-\s", "u").is_match(row))
}

fn classify_rust(content: &str, grammar: &Grammar) -> Decision {
    let (structural, balanced) = structural_source(content, &grammar.analyzer);
    let source = trim(&structural);
    if re!(r"\b(?:struct|enum|trait|union|impl|const|static)\b|\bmacro_rules\s*!", "u").is_match(source) { return decide(Role::Implementation, "authored Rust item declaration"); }
    let aliases = remove_all(source, re!(r"#\[(?:cfg|cfg_attr)\([^\]]*\)\]\s*(?:pub\s+)?type\s+[A-Za-z_]\w*[^;]*;", "gu"));
    if re!(r"\btype\s+[A-Za-z_]\w*", "u").is_match(&aliases) { return decide(Role::Implementation, "domain type alias is owned inside the package"); }
    if !balanced { return decide(Role::Unresolved, "unbalanced lexical structure"); }
    if source.is_empty() { return decide(Role::Declaration, "trivia-only crate"); }
    let functions = function_bodies(source, re!(r"\bfn\s+([A-Za-z_]\w*)[^{}]*\{", "gu"));
    let proc_macros = re!(r"#\[proc_macro(?:_attribute|_derive)?(?:\([^\]]*\))?\]", "gu").find_iter(source).len();
    if !functions.is_empty() && proc_macros == functions.len() && functions.iter().all(|row| !re!(r"\b(?:let|if|for|while|match|loop|unsafe)\b|[+*/%]|\s-\s", "u").is_match(&row.body)) { return decide(Role::Registration, "compiler registration functions only delegate to semantic owner"); }
    if functions.iter().any(|row| !rust_delegated(&row.body, grammar)) { return decide(Role::Implementation, "Rust function body performs non-delegating work"); }
    let mut rest = without_ranges(source, &functions);
    for pattern in [
        re!(r"#!?\[[^\]]*\]", "gu"),
        re!(r"\b(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?extern\s+crate\s+[^;]+;", "gu"),
        re!(r"\b(?:pub(?:\([^)]*\))?\s+)?use\s+[^;]+;", "gu"),
        re!(r"\b(?:pub(?:\([^)]*\))?\s+)?(?:mod|type)\s+[^;{}]+;", "gu"),
        re!(r"\binclude!?\s*\([^;]+;", "gu"),
    ] { rest = remove_all(&rest, pattern); }
    let mut rest = trim(&rest).to_owned();
    let mut previous = String::new();
    while rest != previous {
        previous = rest.clone();
        rest = trim(&re!(r"\b(?:pub\s+)?mod\s+[A-Za-z_]\w*\s*\{(?:\s*(?:\b(?:pub\s+)?(?:use|mod|type)\s+[^;{}]+;|#!?\[[^\]]*\]))*\s*\}", "gu").replace_all(&rest, &mut |_| String::new())).to_owned();
    }
    let macros = re!(r"(?:^|;)\s*((?:[A-Za-z_]\w*::)*[A-Za-z_]\w*)!\s*[({][\s\S]*[)}]\s*;?", "gu").find_iter(&rest);
    let mut macro_rest = rest.clone();
    for found in &macros { macro_rest = macro_rest.replacen(found.text(&rest), "", 1); }
    if !trim(&macro_rest).is_empty() { return decide(Role::Unresolved, "unsupported Rust package form"); }
    if !macros.is_empty() {
        let verdicts: Vec<&str> = macros.iter().map(|found| {
            let path = found.group(&rest, 1).unwrap_or_default();
            let whole = found.text(&rest);
            let body = re!(r"!\s*[({]\s*([\s\S]*?)\s*[)}]\s*;?$", "u").find_at(whole, 0).and_then(|inner| inner.group(whole, 1).map(|text| trim(text).to_owned())).unwrap_or_default();
            if path == "semio_plugin::plugin_exports" || path == "semio_plugin::extension_exports" {
                if re!(r"^(?:[A-Za-z_]\w*(?:::[A-Za-z_]\w*)?)(?:\s*,\s*[A-Za-z_]\w*(?:::[A-Za-z_]\w*)?)*$", "u").is_match(&body) { "admitted" } else { "implementation" }
            } else if path == "inventory::submit" {
                if re!(r"^[A-Za-z_]\w*(?:::[A-Za-z_]\w*)*::new\s*\(\s*&?[A-Za-z_]\w*(?:::[A-Za-z_]\w*)*\s*\)$", "u").is_match(&body) { "admitted" } else { "implementation" }
            } else { "unresolved" }
        }).collect();
        if verdicts.contains(&"implementation") { return decide(Role::Implementation, "registration macro contains an unowned executable body"); }
        if verdicts.contains(&"unresolved") { return decide(Role::Unresolved, "unregistered macro invocation"); }
        return decide(Role::Registration, "registration macro invocations only");
    }
    if !functions.is_empty() { return decide(if functions.iter().all(|row| matches!(row.name.as_str(), "main" | "start" | "bootstrap")) { Role::Bootstrap } else { Role::ThinDelegation }, "Rust functions only delegate to mounted owners"); }
    decide(Role::Declaration, "module, include, re-export, or type wiring only")
}

fn classify_go(content: &str, grammar: &Grammar) -> Decision {
    let (structural, balanced) = structural_source(content, &grammar.analyzer);
    let source = trim(&structural);
    if !balanced { return decide(Role::Unresolved, "unbalanced lexical structure"); }
    if source.is_empty() { return decide(Role::Unresolved, "missing Go package declaration"); }
    let functions = function_bodies(source, re!(r"\bfunc\s+([A-Za-z_]\w*)\s*\([^)]*\)[^{]*\{", "gu"));
    let delegated = |body: &str| -> bool {
        let rows = statements(body);
        !rows.is_empty() && rows.len() <= grammar.max_delegation_statements && rows.iter().all(|row| re!(r"^(?:return\s+)?[A-Za-z_]\w*(?:\.[A-Za-z_]\w*)+\s*\([^{}]*\)$", "u").is_match(row) && !re!(r"\b(?:go|defer|if|for|switch|select|var|const)\b|:=|[+*/%]|\s-\s", "u").is_match(row))
    };
    if functions.iter().any(|row| (row.name != "main" && row.name != "init") || !delegated(&row.body)) { return decide(Role::Implementation, "Go function body performs non-bootstrap work"); }
    let rest = without_ranges(source, &functions);
    let rest = re!(r"^\s*package\s+[A-Za-z_]\w*", "mu").replace_first(&rest, &mut |_| String::new());
    let rest = trim(&re!(r#"\bimport\s*(?:[A-Za-z_.]\w*\s*)?(?:\([^)]*\)|"[^"]*"|'[^']*')"#, "gu").replace_all(&rest, &mut |_| String::new())).to_owned();
    if re!(r"\b(?:func|type|var|const)\b", "u").is_match(&rest) { return decide(Role::Implementation, "Go method, type or runtime declaration remains"); }
    if !rest.is_empty() { return decide(Role::Unresolved, "unsupported Go package form"); }
    if functions.is_empty() { decide(Role::Declaration, "package and import declarations only") } else { decide(Role::Bootstrap, "main or init only delegates to imported owner") }
}

fn tex_structural_source(content: &str) -> String {
    let chars: Vec<char> = content.chars().collect();
    let (mut source, mut index) = (String::new(), 0usize);
    while index < chars.len() {
        if chars[index] != '%' { source.push(chars[index]); index += 1; continue; }
        let escapes = chars[..index].iter().rev().take_while(|c| **c == '\\').count();
        if escapes % 2 == 1 { source.push(chars[index]); index += 1; continue; }
        let Some(end) = (index..chars.len()).find(|at| chars[*at] == '\n') else { break };
        source.push('\n');
        index = end + 1;
    }
    source
}

fn classify_tex(content: &str, grammar: &Grammar) -> Decision {
    let structural = tex_structural_source(content);
    let source = trim(&structural);
    if let Some(found) = re!(r"^\\NeedsTeXFormat\s*\{\s*LaTeX2e\s*\}\s*\\ProvidesPackage\s*\{\s*([A-Za-z0-9]+(?:-[A-Za-z0-9]+)*)\s*\}(?:\s*\[[A-Za-z0-9][A-Za-z0-9 ./,:;()+-]*\])?\s*\\input\s*\{\s*([^{}]+?)\s*\}\s*(?:\\endinput\s*)?$", "u").find_at(source, 0) {
        let target = found.group(source, 2).unwrap_or_default();
        let count = re!(r"\\(?:NeedsTeXFormat|ProvidesPackage|input|endinput)\b", "gu").find_iter(source).len();
        let literal = !re!(r"[\u0000-\u0020\u007f\\^%#{}~$&]", "u").is_match(target) && target.split('/').all(|segment| segment != "." && segment != ".." && re!(r"^[\p{L}\p{N}\p{M}\p{Extended_Pictographic}\p{Regional_Indicator}\u200d._-]+$", "u").is_match(segment));
        if count <= grammar.max_delegation_statements && literal && !target.starts_with('/') && re!(r"(?:^|\/)📐️\.tex$", "u").is_match(target) { return decide(Role::ThinDelegation, "native TeX package identity delegates to one canonical semantic macro leaf"); }
    }
    if re!(r"\\(?:def|edef|gdef|xdef|newcommand|renewcommand|providecommand|NewDocumentCommand|RenewDocumentCommand|cs_new|cs_set|RequirePackage)\b", "u").is_match(source) { return decide(Role::Implementation, "TeX runtime definition or package composition remains in the fixed shim"); }
    decide(Role::Unresolved, "unsupported TeX package shim form")
}

fn css_structural_source(content: &str) -> (String, bool) {
    let chars: Vec<char> = content.chars().collect();
    let (mut out, mut depth, mut index) = (String::new(), 0i64, 0usize);
    while index < chars.len() {
        let ch = chars[index];
        if ch == '/' && chars.get(index + 1) == Some(&'*') {
            let Some(end) = (index + 2..chars.len().saturating_sub(1)).find(|at| chars[*at] == '*' && chars[*at + 1] == '/') else { return (out, false) };
            index = end + 2;
            out.push(' ');
            continue;
        }
        if ch == '"' || ch == '\'' {
            let mut end = index + 1;
            while end < chars.len() && chars[end] != ch { end += if chars[end] == '\\' { 2 } else { 1 }; }
            if end >= chars.len() { return (out, false); }
            out.extend(&chars[index..=end]);
            index = end + 1;
            continue;
        }
        if ch == '{' { depth += 1; }
        if ch == '}' { depth -= 1; }
        out.push(ch);
        index += 1;
    }
    (out, depth == 0)
}

fn classify_css(content: &str, grammar: &Grammar) -> Decision {
    let (structural, balanced) = css_structural_source(content);
    let source = trim(&structural);
    if !balanced { return decide(Role::Unresolved, "unbalanced lexical structure"); }
    if source.is_empty() { return decide(Role::Declaration, "trivia-only stylesheet"); }
    let rows: Vec<&str> = source.split(';').map(trim).filter(|row| !row.is_empty()).collect();
    if rows.iter().any(|row| row.contains('{') || row.contains('}')) { return decide(Role::Implementation, "authored stylesheet rule"); }
    let wiring = |row: &str| re!(r#"^@import\s+(?:url\(\s*(["']?)[^"')\s]+\1\s*\)|(["'])[^"']+\2)(?:\s+[^;{}]*)?$"#, "u").is_match(row) || re!(r#"^@source\s+(?:not\s+)?(["'])[^"']+\1$"#, "u").is_match(row);
    if rows.len() <= grammar.max_delegation_statements && rows.iter().all(|row| wiring(row)) { return decide(Role::Declaration, "stylesheet import and source wiring only"); }
    if rows.iter().any(|row| !row.starts_with('@')) { return decide(Role::Implementation, "authored stylesheet declaration"); }
    decide(Role::Unresolved, "unsupported stylesheet package form")
}

/// 🧪️ Returns one shared, justified decision for discovery and normalization.
pub fn classify_package_source(content: &str, grammar: &Grammar) -> Decision {
    match grammar.analyzer.as_str() {
        "rust" => return classify_rust(content, grammar),
        "typescript" | "javascript" => return classify_ecma(content, grammar),
        "go" => return classify_go(content, grammar),
        "tex" => return classify_tex(content, grammar),
        "css" => return classify_css(content, grammar),
        _ => {}
    }
    let (structural, balanced) = structural_source(content, &grammar.analyzer);
    let source = trim(&structural);
    if !balanced { return decide(Role::Unresolved, "unbalanced lexical structure"); }
    if source.is_empty() { return decide(Role::Declaration, "trivia-only source"); }
    if grammar.analyzer == "python" {
        if re!(r"^(?:\s*(?:from\s+\S+\s+import\s+[^\n]+|import\s+[^\n]+|__all__\s*=\s*\[[^\]]*\])\s*)+$", "u").is_match(source) { return decide(Role::Declaration, "Python import or export declarations only"); }
        return if re!(r"^(?:async\s+)?def\s|^class\s", "mu").is_match(source) { decide(Role::Implementation, "Python function or class declaration") } else { decide(Role::Unresolved, "unsupported Python package form") };
    }
    if grammar.analyzer == "c-cpp" {
        if re!(r"^\s*#\s*define\s+[A-Za-z_]\w*\s*\([^\n]*\)", "mu").is_match(source) { return decide(Role::Implementation, "C or C++ function-like macro definition"); }
        if re!(r"\b(?:class|struct|union|enum)\s+\w+[^;{]*\{|\w+\s*\([^;{}]*\)\s*\{", "u").is_match(source) { return decide(Role::Implementation, "C or C++ definition"); }
        return if re!(r"^(?:\s*(?:#\s*(?:include|pragma)\b[^\n]*|(?:using|typedef|extern)\b[^;]*;)\s*)+$", "su").is_match(source) { decide(Role::Declaration, "C or C++ declarations only") } else { decide(Role::Unresolved, "unsupported C or C++ package form") };
    }
    if re!(r"\b(?:class|record|struct|interface|enum)\b|\b(?:public|private|protected|internal)\s+(?:static\s+)?\w+[<\w, >]*\s+\w+\s*\(", "u").is_match(source) { return decide(Role::Implementation, ".NET type or method definition"); }
    let rest = re!(r"^(?:global\s+)?using\s+[^;]+;", "gmu").replace_all(source, &mut |_| String::new());
    let rest = trim(&re!(r"^namespace\s+[\w.]+\s*;?$", "gmu").replace_all(&rest, &mut |_| String::new())).to_owned();
    if rest.is_empty() { decide(Role::Declaration, ".NET namespace or using declarations only") } else { decide(Role::Unresolved, "unsupported .NET package form") }
}

fn tool_metadata(content: &str, validator: &str, grammar: &Grammar, cancelled: &dyn Fn() -> bool) -> bool {
    let (source, balanced) = structural_source(content, &grammar.analyzer);
    if validator == "command-router" { return (grammar.analyzer == "typescript" || grammar.analyzer == "javascript") && command_router_module(content, grammar.max_delegation_statements, cancelled); }
    if !balanced { return false; }
    if re!(r"\bexport\s+(?:interface|type|enum|class|const|let|var|function)\b", "u").is_match(&source) { return false; }
    if validator == "pytest-configuration" { return re!(r"\bpytest\b", "u").is_match(&source) && !re!(r"\b(?:def|class)\b", "u").is_match(&source); }
    if validator == "eslint-configuration" { return ecma_data_module(&source) && re!(r"\beslint\b", "iu").is_match(content); }
    if validator == "vitest-configuration" || validator == "tool-config-vitest" { return configuration(content, &source, r#"from\s+["']vitest\/config["']"#); }
    let token = match validator {
        "tool-config-tailwind" => r"\b(?:tailwind|content|theme|plugins)\b",
        "tool-config-postcss" => r"\b(?:postcss|plugins)\b",
        "tool-config-eslint" => r"\beslint\b",
        "tool-config-dependency-cruiser" => r"\b(?:dependency|forbidden|options)\b",
        _ => return false,
    };
    ecma_data_module(&source) && Regex::new(token, "iu").is_ok_and(|pattern| pattern.is_match(content))
}

fn identifiers(value: &str) -> Vec<String> { re!(r"\b[A-Za-z_$][\w$]*\b", "gu").find_iter(value).iter().map(|found| found.text(value).to_owned()).collect() }

fn configuration(content: &str, source: &str, module_pattern: &str) -> bool {
    if !Regex::new(module_pattern, "u").is_ok_and(|pattern| pattern.is_match(content)) || !re!(r"\bexport\s+default\s+defineConfig\s*\(", "u").is_match(source) || re!(r"\b(?:class|interface|type|enum|namespace)\b", "u").is_match(source) || re!(r"\b(?:fetch|writeFile\w*|appendFile\w*|rm\w*|unlink\w*|spawn\w*|exec\w*|listen|connect)\s*\(", "u").is_match(source) { return false; }
    let mut declarations: Vec<(String, String)> = Vec::new();
    let (mut conditionals, mut root) = (Vec::new(), String::new());
    for statement in statements(source) {
        if re!(r"^import\b", "u").is_match(&statement) { continue; }
        if re!(r"^export\s+default\s+defineConfig\s*\(", "u").is_match(&statement) { if !root.is_empty() { return false; } root = statement; continue; }
        if let Some(found) = re!(r"^(?:const\s+([A-Za-z_$][\w$]*)|function\s+([A-Za-z_$][\w$]*))", "u").find_at(&statement, 0) {
            let name = found.group(&statement, 1).or_else(|| found.group(&statement, 2)).unwrap_or_default().to_owned();
            if let Some(slot) = declarations.iter_mut().find(|(known, _)| *known == name) { slot.1 = statement; } else { declarations.push((name, statement)); }
            continue;
        }
        if re!(r"^if\s*\([\s\S]*\)\s*\{\s*[A-Za-z_$][\w$]*\.push\s*\([\s\S]*\)\s*;?\s*\}$", "u").is_match(&statement) { conditionals.push(statement); continue; }
        return false;
    }
    if root.is_empty() { return false; }
    let declared = |name: &str| declarations.iter().find(|(known, _)| known == name).map(|(_, text)| text.as_str());
    let mut referenced: Vec<String> = Vec::new();
    for name in identifiers(&root) { if declared(&name).is_some() && !referenced.contains(&name) { referenced.push(name); } }
    let mut size = usize::MAX;
    while size != referenced.len() {
        size = referenced.len();
        for name in referenced.clone() {
            for dependency in identifiers(declared(&name).unwrap_or_default()) { if declared(&dependency).is_some() && !referenced.contains(&dependency) { referenced.push(dependency); } }
        }
    }
    if declarations.iter().any(|(name, _)| !referenced.contains(name)) { return false; }
    conditionals.iter().all(|statement| re!(r"^if\s*\([\s\S]*\)\s*\{\s*([A-Za-z_$][\w$]*)\.push", "u").find_at(statement, 0).and_then(|found| found.group(statement, 1).map(str::to_owned)).is_some_and(|target| referenced.contains(&target)))
}

/// 💊️ Classifies an explicitly dispositioned source-format fixed/configurable package entry.
pub fn classify_package_source_disposition(content: &str, disposition: &Disposition, grammar: &Grammar, cancelled: &dyn Fn() -> bool) -> Role {
    if disposition.validator == "package-glue" { return classify_package_source(content, grammar).role; }
    if tool_metadata(content, &disposition.validator, grammar, cancelled) { Role::ToolMetadata } else { Role::Unresolved }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
