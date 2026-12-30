//! 🧪 Bounded literal-list validation prototype for neutral ticket cases.
use std::env;

const MAX_FORMULA: usize = 255;
const MAX_DRAFT: usize = 128;
const MAX_ITEMS: usize = 32;
const MAX_ITEM: usize = 32;

fn atom(value: &str) -> bool {
    !value.is_empty() && value.len() <= MAX_ITEM
        && value.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}

pub fn classify(formula: &str, kind: &str, value: &str, allow_blank: bool, show_error: bool, style: &str) -> &'static str {
    if formula.len() > MAX_FORMULA || formula.len() < 3 || !formula.starts_with('"') || !formula.ends_with('"') {
        return "indeterminate";
    }
    let inner = &formula[1..formula.len() - 1];
    let mut count = 0usize;
    for item in inner.split(',') {
        count += 1;
        if count > MAX_ITEMS || !atom(item) { return "indeterminate"; }
    }
    if kind == "blank" { return if allow_blank { "accept" } else { "indeterminate" }; }
    if kind != "text" || value.len() > MAX_DRAFT || !atom(value) { return "indeterminate"; }
    let mut case_only = false;
    for item in inner.split(',') {
        if item == value { return "accept"; }
        case_only |= item.eq_ignore_ascii_case(value);
    }
    if case_only { return "indeterminate"; }
    if !show_error { return "no-alert"; }
    match style { "stop" => "reject", "warning" => "warning", _ => "indeterminate" }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 6 { std::process::exit(2); }
    let allow = match args[3].as_str() { "true" => true, "false" => false, _ => std::process::exit(2) };
    let show = match args[4].as_str() { "true" => true, "false" => false, _ => std::process::exit(2) };
    println!("{}", classify(&args[0], &args[1], &args[2], allow, show, &args[5]));
}
