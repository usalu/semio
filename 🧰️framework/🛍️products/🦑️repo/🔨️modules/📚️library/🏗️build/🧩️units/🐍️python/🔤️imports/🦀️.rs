//! 🧾️ Reads public Python planning facts from logical import statements.

use super::tokens::{delta,lines,Kind,Token};

pub struct Import {
    pub module: String,
    pub level: usize,
    pub names: Vec<String>,
    pub bound: Vec<(String,bool)>,
}

fn token_at<'a>(tokens: &[Token<'a>], index: usize) -> &'a str {
    tokens.get(index).map_or("", |token| token.text)
}

fn dotted(tokens: &[Token<'_>], next: &mut usize) -> String {
    let mut name = String::new();
    while let Some(token) = tokens.get(*next).filter(|token| token.kind==Kind::Name && !matches!(token.text, "as" | "import")) {
        name.push_str(token.text);
        *next += 1;
        if token_at(tokens, *next) != "." || !tokens.get(*next + 1).is_some_and(|token| token.kind==Kind::Name) { break; }
        name.push('.');
        *next += 1;
    }
    name
}

fn alias<'a>(tokens: &[Token<'a>], next: &mut usize)->Option<&'a str>{
    if token_at(tokens,*next)!="as"{return None;}
    let token=tokens.get(*next+1).filter(|token|token.kind==Kind::Name)?;
    *next+=2;
    Some(token.text)
}

pub fn parse_import(tokens: &[Token<'_>]) -> Option<Import> {
    let first = tokens.first()?.text;
    let mut next = 1;
    let mut level = 0;
    let mut names = Vec::new();
    let mut bound = Vec::new();
    let mut module = String::new();
    match first {
        "import" => loop {
            let name = dotted(tokens, &mut next);
            if name.is_empty() { return None; }
            let alias=alias(tokens,&mut next);
            bound.push((alias.unwrap_or_else(||name.split('.').next().unwrap()).into(),alias==Some(name.as_str())));
            names.push(name);
            if token_at(tokens, next) != "," { break; }
            next += 1;
            if next == tokens.len() { break; }
        },
        "from" => {
            while matches!(token_at(tokens, next), "." | "...") {
                level += tokens[next].text.len();
                next += 1;
            }
            module = dotted(tokens, &mut next);
            if token_at(tokens, next) != "import" { return None; }
            next += 1;
            if token_at(tokens,next)=="*"{return Some(Import{module,level,names:vec!["*".into()],bound:vec![("*".into(),true)]});}
            if token_at(tokens, next) == "(" { next += 1; }
            while let Some(name) = tokens.get(next).filter(|token| token.kind==Kind::Name) {
                names.push(name.text.to_owned());
                next += 1;
                let alias=alias(tokens,&mut next);
                bound.push((alias.unwrap_or(name.text).into(),alias==Some(name.text)));
                if token_at(tokens, next) != "," { break; }
                next += 1;
            }
        }
        _ => return None,
    }
    Some(Import { module, level, names, bound })
}

pub fn header_body(tokens: &[Token<'_>]) -> Option<usize> {
    let header = token_at(tokens, 0);
    if !(matches!(header, "if" | "elif" | "else" | "try" | "except" | "finally" | "with" | "for" | "while" | "def" | "class")
        || header == "async" && matches!(token_at(tokens, 1), "for" | "def" | "with")) { return None; }
    let (mut depth, mut lambdas) = (0, 0);
    for (index, token) in tokens.iter().enumerate() {
        depth += delta(token.text);
        if depth != 0 { continue; }
        if token.text == "lambda" { lambdas += 1; }
        if token.text == ":" {
            if lambdas == 0 { return Some(index + 1); }
            lambdas -= 1;
        }
    }
    Some(tokens.len())
}

fn statement_imports(tokens: &[Token<'_>], imports: &mut Vec<Import>) {
    let tokens = &tokens[header_body(tokens).unwrap_or(0)..];
    let (mut depth, mut start) = (0, 0);
    for (index, token) in tokens.iter().enumerate() {
        depth += delta(token.text);
        if depth == 0 && token.text == ";" {
            imports.extend(parse_import(&tokens[start..index]));
            start = index + 1;
        }
    }
    imports.extend(parse_import(&tokens[start..]));
}

/// 🔤️ Scans the logical lines the unit graph needs and defers ambiguous lexical inputs to the full planner.
pub(super) fn scan(text: &str, cancelled: &dyn Fn() -> bool) -> Result<Vec<Import>, i32> {
    let mut imports=Vec::new();
    lines(text,cancelled,|line|{statement_imports(&line.tokens,&mut imports);Ok(())})?;
    Ok(imports)
}
