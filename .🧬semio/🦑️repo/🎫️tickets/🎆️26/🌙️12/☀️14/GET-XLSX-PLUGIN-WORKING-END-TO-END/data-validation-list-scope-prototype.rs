//! 🧪 Ticket-only source-bound, one-rule-per-turn list validation model.
#[path = "data-validation-list-prototype.rs"]
mod literal;
use std::{env, hint::black_box, time::Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Source { snapshot: usize, generation: u64, revision: [u8; 32] }

#[derive(Clone, Copy)]
enum Draft { Blank, Text { bytes: [u8; 32], len: u8 }, Unsupported }

impl Draft {
    fn new(kind: &str, value: &str) -> Self {
        if kind == "blank" { return Self::Blank; }
        if kind != "text" || value.len() > 32 || !value.is_ascii() { return Self::Unsupported; }
        let mut bytes = [0; 32];
        bytes[..value.len()].copy_from_slice(value.as_bytes());
        Self::Text { bytes, len: value.len() as u8 }
    }
}

#[derive(Clone)]
struct Rule {
    scope: String, formula: String, show: Option<bool>, style: String,
    allow: bool, kind: String, markup: bool, formula2: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step { Pending, Progress, Complete(&'static str), Cancelled, Stale }

fn coordinate(value: &str) -> Option<(u32, u32)> {
    let v = value.as_bytes();
    let mut i = 0usize;
    if v.get(i) == Some(&b'$') { i += 1; }
    let start = i;
    let mut column = 0u32;
    while let Some(&c @ b'A'..=b'Z') = v.get(i) {
        column = column.checked_mul(26)?.checked_add(u32::from(c - b'A' + 1))?;
        i += 1;
    }
    if i == start || column == 0 || column > 16_384 { return None; }
    if v.get(i) == Some(&b'$') { i += 1; }
    let start = i;
    let mut row = 0u32;
    while let Some(&c @ b'0'..=b'9') = v.get(i) {
        row = row.checked_mul(10)?.checked_add(u32::from(c - b'0'))?;
        i += 1;
    }
    if i == start || i != v.len() || row == 0 || row > 1_048_576 { return None; }
    Some((row, column))
}

fn applies(scope: &str, target: (u32, u32)) -> Option<bool> {
    if scope.len() > 256 { return None; }
    let mut count = 0usize;
    let mut found = false;
    for range in scope.split_ascii_whitespace() {
        count += 1;
        if count > 64 { return None; }
        let (first, last) = range.split_once(':').unwrap_or((range, range));
        let ((r1, c1), (r2, c2)) = (coordinate(first)?, coordinate(last)?);
        if r1 > r2 || c1 > c2 { return None; }
        found |= (r1..=r2).contains(&target.0) && (c1..=c2).contains(&target.1);
    }
    if count == 0 { None } else { Some(found) }
}

fn project(rule: &Rule, target: (u32, u32), draft: Draft) -> &'static str {
    if !rule.markup { return "indeterminate"; }
    match applies(&rule.scope, target) {
        Some(false) => return "not-applicable",
        None => return "indeterminate",
        Some(true) => {}
    }
    if rule.kind != "list" { return "indeterminate"; }
    if rule.formula.is_empty() || rule.formula2.is_some() { return "indeterminate"; }
    if rule.show != Some(true) { return "no-alert"; }
    match draft {
        Draft::Blank => literal::classify(&rule.formula, "blank", "", rule.allow, true, &rule.style),
        Draft::Text { bytes, len } => {
            let Ok(value) = std::str::from_utf8(&bytes[..usize::from(len)]) else { return "indeterminate"; };
            literal::classify(&rule.formula, "text", value, rule.allow, true, &rule.style)
        }
        Draft::Unsupported => "indeterminate",
    }
}

struct Cursor {
    source: Source, rules_ptr: usize, rules_len: usize, target: (u32, u32), draft: Draft,
    index: usize, found: Option<&'static str>, terminal: Option<Step>,
}

impl Cursor {
    fn new(source: Source, rules: &[Rule], target: &str, draft: Draft) -> Option<Self> {
        if target.len() > 32 { return None; }
        Some(Self { source, rules_ptr: rules.as_ptr() as usize, rules_len: rules.len(), target: coordinate(target)?, draft, index: 0, found: None, terminal: None })
    }

    fn advance(&mut self, source: Source, rules: &[Rule], admitted: bool, cancelled: bool) -> Step {
        if !admitted { return Step::Pending; }
        if self.source != source || self.rules_ptr != rules.as_ptr() as usize || self.rules_len != rules.len() {
            self.terminal = Some(Step::Stale);
            return Step::Stale;
        }
        if let Some(step) = self.terminal { return step; }
        if cancelled { self.terminal = Some(Step::Cancelled); return Step::Cancelled; }
        let Some(rule) = rules.get(self.index) else {
            let result = Step::Complete(self.found.unwrap_or("not-applicable"));
            self.terminal = Some(result);
            return result;
        };
        if self.index == 256 {
            let result = Step::Complete("indeterminate");
            self.terminal = Some(result);
            return result;
        }
        self.index += 1;
        let result = project(rule, self.target, self.draft);
        if result != "not-applicable" {
            self.found = Some(if self.found.is_some() { "indeterminate" } else { result });
        }
        Step::Progress
    }
}

fn label(step: Step) -> String {
    match step {
        Step::Pending => "pending".into(), Step::Progress => "progress".into(),
        Step::Complete(outcome) => format!("complete:{outcome}"),
        Step::Cancelled => "cancelled".into(), Step::Stale => "stale".into(),
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let source = Source { snapshot: 1, generation: 1, revision: [0; 32] };
    match args.first().map(String::as_str) {
        Some("--scope") => {
            let count: usize = args[4].parse().expect("rule count");
            assert_eq!(args.len(), 5 + count * 8);
            let mut rules = Vec::with_capacity(count);
            for item in args[5..].chunks_exact(8) {
                let show = match item[2].as_str() { "true" => Some(true), "false" => Some(false), "null" => None, _ => panic!("show") };
                rules.push(Rule { scope: item[0].clone(), formula: item[1].clone(), show, style: item[3].clone(), allow: item[4] == "true", kind: item[5].clone(), markup: item[6] == "true", formula2: if item[7] == "null" { None } else { Some(item[7].clone()) } });
            }
            let mut cursor = Cursor::new(source, &rules, &args[1], Draft::new(&args[2], &args[3])).expect("target");
            for _ in 0..=258 {
                if let Step::Complete(outcome) = cursor.advance(source, &rules, true, false) { println!("{outcome}"); return; }
            }
            panic!("scope did not finish");
        }
        Some("--lifecycle") => {
            let rules = vec![Rule { scope: "A1".into(), formula: "\"Red,Blue\"".into(), show: Some(true), style: "stop".into(), allow: true, kind: "list".into(), markup: true, formula2: None }];
            let foreign = rules.clone();
            let mut cursor = Cursor::new(source, &rules, "A1", Draft::new("text", "Red")).unwrap();
            let stale = Source { generation: 2, ..source };
            let mut output = Vec::new();
            for event in &args[1..] {
                let step = match event.as_str() {
                    "step" => cursor.advance(source, &rules, true, false),
                    "unfunded" => cursor.advance(source, &rules, false, false),
                    "stale" => cursor.advance(stale, &rules, true, false),
                    "unfunded-stale" => cursor.advance(stale, &rules, false, false),
                    "cancel" => cursor.advance(source, &rules, true, true),
                    "foreign" => cursor.advance(source, &foreign, true, false),
                    _ => panic!("event"),
                };
                output.push(label(step));
            }
            println!("{}", output.join(","));
        }
        Some("--measure") => {
            let scope = std::iter::repeat_n("A1", 64).collect::<Vec<_>>().join(" ");
            let formula = format!("\"{}\"", (0..31).map(|i| format!("{i:07}")).collect::<Vec<_>>().join(","));
            let rule = Rule { scope, formula, show: Some(true), style: "stop".into(), allow: true, kind: "list".into(), markup: true, formula2: None };
            assert!(rule.scope.len() <= 256 && rule.formula.len() <= 255);
            let draft = Draft::new("text", "ZZZZ");
            let loops = 20_000u128;
            let start = Instant::now();
            for _ in 0..loops { black_box(project(black_box(&rule), (1, 1), draft)); }
            println!("scope_bytes={},formula_bytes={},cursor_bytes={},iterations={},ns_per_rule={}", rule.scope.len(), rule.formula.len(), std::mem::size_of::<Cursor>(), loops, start.elapsed().as_nanos() / loops);
        }
        _ => std::process::exit(2),
    }
}
