//! 🚩️ Names the selectors the build front door accepts before an operation.

#[derive(Clone, Copy)]
pub enum BuildValueOption {
    Language,
    Tool,
    Workers,
    GraphPolicy,
}

impl BuildValueOption {
    pub fn named(flag: &str) -> Option<Self> {
        Some(match flag {
            "--language" => Self::Language,
            "--tool" => Self::Tool,
            "--workers" => Self::Workers,
            "--graph-policy" => Self::GraphPolicy,
            _ => return None,
        })
    }
}

pub fn subcommand(argv: &[String]) -> Option<&str> {
    let mut args = argv.iter().map(String::as_str);
    while let Some(word) = args.next() {
        let (key, value) = word.split_once('=').map_or((word, None), |(key, value)| (key, Some(value)));
        if word == "--" { return None; }
        if BuildValueOption::named(key).is_some() {
            if value.is_none() && args.next()?.starts_with('-') { return None; }
        } else if !word.starts_with('-') {
            return Some(word);
        }
    }
    None
}
