
/// 🚪️ Whether a word starts the command line of `repo`: its installed binary by name or path, or the launcher at the checkout root.
fn starts_repo(word: &str, root: &str) -> bool {
    let word = word.replace('\\', "/");
    let root = root.replace('\\', "/");
    let local = word.strip_prefix(root.trim_end_matches('/')).filter(|_| !root.is_empty()).map_or(word.as_str(), |rest| rest.trim_start_matches('/'));
    matches!(word.rsplit('/').next(), Some("repo" | "repo.exe")) || local.trim_start_matches("./") == "📜️script.ts"
}

/// 🚫️ Why a command line handed to a runner is refused: it starts `repo` with a command that is not published or that needs a person.
pub fn refused_inside_runner(words: &[String], root: &str) -> Option<(String, Localized)> {
    let tokens: Vec<&str> = words
        .iter()
        .flat_map(|word| word.split(|c: char| c.is_whitespace() || matches!(c, ';' | '&' | '|' | '(' | ')')))
        .map(|token| token.trim_matches(['"', '\'']))
        .filter(|token| !token.is_empty())
        .collect();
    let declared = commands();
    tokens.iter().enumerate().filter(|(_, token)| starts_repo(token, root)).find_map(|(at, _)| {
        let mut rest = tokens[at + 1..].iter().skip_while(|token| starts_repo(token, root));
        let (mut path, mut passed) = (Vec::new(), Vec::new());
        while let Some(token) = rest.next() {
            if matches!(*token, "--repo" | "--language" | "--format") {
                rest.next();
            } else if let Some(flag) = token.strip_prefix("--") {
                passed.push(flag.split('=').next().unwrap_or_default().to_owned());
            } else {
                path.push(*token);
            }
        }
        let row = (1..=path.len().min(3)).rev().find_map(|length| declared.iter().find(|row| row["name"] == path[..length].join(" ").as_str()))?;
        let name = row["name"].as_str()?.to_owned();
        if let Some(reason) = row["mcp"].get("excluded") {
            return Some((name, serde_json::from_value(reason.clone()).ok()?));
        }
        let flags: Vec<Flag> = serde_json::from_value(row["flags"].clone()).unwrap_or_default();
        let effects: Vec<Effect> = serde_json::from_value(row["effects"].clone()).unwrap_or_default();
        effects_with(&effects, flags.iter(), &passed).contains(&Effect::Person).then(|| (name, Localized { en: "It needs a person.".to_owned(), de: "Dafür braucht es eine Person.".to_owned() }))
    })
}
