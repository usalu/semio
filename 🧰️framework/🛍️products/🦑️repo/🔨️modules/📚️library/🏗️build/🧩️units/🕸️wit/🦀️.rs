//! 🕸️ Derives the compilation-unit package names and reference edges from WIT sources.

use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap};

#[path = "🧱️canonical/🦀️.rs"]
pub(super) mod canonical;

const UNAVAILABLE: i32 = 75;
const CANCELLED: i32 = 130;

fn check(cancelled: &dyn Fn() -> bool) -> Result<(), i32> {
    if cancelled() { Err(CANCELLED) } else { Ok(()) }
}

fn digits(bytes: &[u8], start: usize, maximum: usize) -> usize {
    start + bytes[start..].iter().take(maximum).take_while(|byte| byte.is_ascii_digit()).count()
}

fn version(bytes: &[u8]) -> Option<usize> {
    let bytes = &bytes[..bytes.len().min(80)];
    let mut at = 1;
    for field in 0..3 {
        let end = digits(bytes, at, bytes.len());
        if end == at { return None; }
        at = end;
        if field < 2 {
            if bytes.get(at) != Some(&b'.') { return None; }
            at += 1;
        }
    }
    for separator in [b'-', b'+'] {
        if bytes.get(at) == Some(&separator) {
            let count = bytes[at + 1..].iter().take_while(|byte| byte.is_ascii_alphanumeric() || matches!(byte,b'.'|b'-')).count();
            if count > 0 { at += count + 1; }
        }
    }
    Some(at)
}

struct Lexed<'a>{tokens:Vec<&'a str>,error:Option<String>}

fn lex<'a>(text: &'a str, cancelled: &dyn Fn() -> bool, limit:usize) -> Result<Lexed<'a>, i32> {
    let bytes = text.as_bytes();
    let mut tokens = Vec::new();
    let mut error=None;
    let mut at = 0;
    while at < bytes.len() {
        check(cancelled)?;
        if bytes[at..].starts_with(b"//") {
            at += bytes[at..].iter().position(|&byte|byte==b'\n').unwrap_or(bytes.len()-at);
            continue;
        }
        if bytes[at..].starts_with(b"/*") {
            let mut depth = 1;
            at += 2;
            while at < bytes.len() && depth > 0 {
                check(cancelled)?;
                if bytes[at..].starts_with(b"/*") { depth += 1; at += 2; }
                else if bytes[at..].starts_with(b"*/") { depth -= 1; at += 2; }
                else { at += 1; }
            }
            if depth>0 && error.is_none() { error=Some("unterminated block comment".into()); }
            continue;
        }
        let letter = at + usize::from(bytes[at]==b'%');
        let length = if bytes[at] == b'@' {
            version(&bytes[at..]).unwrap_or(1)
        } else if bytes.get(letter).is_some_and(u8::is_ascii_alphabetic) {
            let tail = bytes[letter + 1..].iter().take(199-(letter-at))
                .take_while(|byte| byte.is_ascii_alphanumeric() || **byte==b'-').count();
            letter-at+tail+1
        } else if bytes[at].is_ascii_digit() {
            digits(bytes,at,40)-at
        } else if bytes[at..].starts_with(b"->") {
            2
        } else if b"{}()<>,:;=.@/*".contains(&bytes[at]) {
            1
        } else {
            let character=text[at..].chars().next().unwrap();
            if error.is_none() && (character=='\u{85}' || (!character.is_whitespace() && character!='\u{feff}')) {
                let quoted=if character.len_utf16()==2 {
                    format!("\"\\u{:04x}\"",character.encode_utf16(&mut [0;2])[0])
                }else{serde_json::to_string(&character).unwrap()};
                error=Some(format!("unexpected character {quoted}"));
            }
            at += character.len_utf8();
            continue;
        };
        if tokens.len()>=limit { return Err(UNAVAILABLE); }
        tokens.push(&text[at..at+length]);
        at += length;
    }
    Ok(Lexed{tokens,error})
}

fn delta(token: &str) -> i32 {
    match token { "{"|"("|"<" => 1, "}"|")"|">" => -1, _ => 0 }
}

fn keyword(tokens: &[&str], mut at: usize, cancelled: &dyn Fn() -> bool) -> Result<usize,i32> {
    while tokens.get(at)==Some(&"@") {
        at += 2;
        if tokens.get(at)==Some(&"(") {
            let mut depth = 0;
            while at<tokens.len() {
                check(cancelled)?;
                depth += delta(tokens[at]);
                at += 1;
                if depth==0 { break; }
            }
        }
    }
    Ok(at.min(tokens.len()))
}

fn end(tokens: &[&str], start: usize, verb: &str, cancelled: &dyn Fn() -> bool) -> Result<usize,i32> {
    let block = matches!(verb,"record"|"variant"|"enum"|"flags"|"resource"|"interface"|"world");
    let mut depth = 0;
    let mut iface = false;
    for index in start..tokens.len() {
        check(cancelled)?;
        let token = tokens[index];
        depth += delta(token);
        if depth==0 && token==";" { return Ok(index+1); }
        if depth==0 && token=="}" {
            let semicolon = tokens.get(index+1)==Some(&";");
            if block || !semicolon && matches!(verb,"import"|"export") && iface {
                return Ok(index+1+usize::from(semicolon));
            }
        }
        iface |= token.contains("interface");
    }
    Ok(tokens.len())
}

fn package_name(token: &str) -> bool {
    token.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && token.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte==b'-')
}

#[derive(Default)]
struct Parsed {
    declaration: Option<String>,
    references: Vec<(String,Option<String>)>,
}

fn references(tokens: &[&str], parsed: &mut Parsed, remaining: usize, cancelled: &dyn Fn() -> bool) -> Result<(),i32> {
    if remaining==0 { return Err(UNAVAILABLE); }
    let mut at = 0;
    while at<tokens.len() {
        check(cancelled)?;
        let head = keyword(tokens,at,cancelled)?;
        let verb = tokens.get(head).copied().unwrap_or_default();
        let stop = end(tokens,head,verb,cancelled)?;
        let item = &tokens[at..stop];
        if matches!(verb,"interface"|"world") {
            if let Some(first) = item.iter().position(|&token|token=="{") {
                if let Some(last) = item.iter().rposition(|&token|token=="}").filter(|last|*last>first) {
                    references(&item[first+1..last],parsed,remaining-1,cancelled)?;
                }
            }
        }
        if matches!(verb,"use"|"include"|"import"|"export") {
            if let Some(index) = item.windows(4).position(|row|package_name(row[0])&&row[1]==":"&&package_name(row[2])&&row[3]=="/") {
                let name = format!("{}:{}",item[index],item[index+2]);
                let version = item.get(index+5).and_then(|token|token.strip_prefix('@')).map(str::to_owned);
                parsed.references.push((name,version));
            }
        }
        at = stop;
    }
    Ok(())
}

fn basename(package: &str) -> &str { package.split('@').next().unwrap_or_default() }

pub(super) fn plan(
    mut files: Vec<String>, mut read: impl FnMut(&str) -> Result<String,i32>, depth: usize, cancelled: &dyn Fn() -> bool,
) -> Result<(Value,Value,usize),i32> {
    files.sort_unstable();
    let mut positions = HashMap::new();
    let mut packages: Vec<(String,Vec<String>,Parsed)> = Vec::new();
    for file in files {
        check(cancelled)?;
        let directory = file.rsplit_once('/').map_or("",|(directory,_)|directory);
        let index = *positions.entry(directory.to_owned()).or_insert_with(|| {
            packages.push((directory.to_owned(),Vec::new(),Parsed::default()));
            packages.len()-1
        });
        let content = read(&file)?;
        let tokens = lex(&content,cancelled,usize::MAX)?.tokens;
        let parsed = &mut packages[index].2;
        let items = if tokens.first()==Some(&"package") {
            let end = tokens.iter().position(|&token|token==";").unwrap_or(tokens.len());
            if parsed.declaration.is_none() { parsed.declaration=Some(tokens[1..end].concat()); }
            &tokens[(end+1).min(tokens.len())..]
        } else { &tokens };
        references(items,parsed,depth,cancelled)?;
        packages[index].1.push(file);
    }
    let mut count = HashMap::new();
    let mut by_name: HashMap<&str,Vec<usize>> = HashMap::new();
    for (index,(_,_,parsed)) in packages.iter().enumerate() {
        check(cancelled)?;
        if let Some(package) = parsed.declaration.as_deref() {
            *count.entry(package).or_insert(0usize) += 1;
            by_name.entry(basename(package)).or_default().push(index);
        }
    }
    let ids = packages.iter().map(|(directory,_,parsed)| match parsed.declaration.as_deref() {
        Some(package) if count[package]==1 => format!("wit:{package}"),
        package => format!("wit:{}#{directory}",package.unwrap_or("anonymous")),
    }).collect::<Vec<_>>();
    let mut edges = Vec::new();
    let mut units = Vec::new();
    let mut total = 0;
    for (index,(directory,files,parsed)) in packages.iter().enumerate() {
        check(cancelled)?;
        let own = parsed.declaration.as_deref().map(basename);
        let mut related = BTreeSet::new();
        for (reference,version) in &parsed.references {
            check(cancelled)?;
            if own==Some(reference.as_str()) { continue; }
            if let Some(candidates) = by_name.get(reference.as_str()) {
                let expected = version.as_ref().map(|version|format!("{reference}@{version}"));
                let first = *candidates.iter().find(|&&candidate|expected.is_none()||packages[candidate].2.declaration==expected).unwrap_or(&candidates[0]);
                if first!=index { related.insert((&ids[first],first)); }
            }
        }
        let dependencies = related.iter().map(|(id,_)|json!({"unit":id,"use":"interface"})).collect::<Vec<_>>();
        edges.push(related.iter().map(|(_,index)|*index).collect::<Vec<_>>());
        total += dependencies.len();
        let argv = ["wit","check"].into_iter().chain(files.iter().map(String::as_str)).collect::<Vec<_>>();
        units.push(json!({"id":ids[index],"language":"wit","kind":"library","label":parsed.declaration.as_deref().unwrap_or(directory),
            "sources":files,"inputs":[],"dependencies":dependencies,"externals":[],"interface":{"kind":"wit-world"},"outputs":["package.json"],
            "toolchain":{"id":"owned wit parser v1","parts":[]},"action":{"argv":argv,"env":{"SEMIO_WIT_DIRECTORY":directory}}}));
    }
    Ok((json!({"version":1,"units":units}),json!(edges),total))
}
