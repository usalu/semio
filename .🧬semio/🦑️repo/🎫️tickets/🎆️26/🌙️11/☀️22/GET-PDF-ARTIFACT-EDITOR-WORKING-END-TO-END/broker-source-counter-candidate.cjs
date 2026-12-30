const fs=require("node:fs"), path=require("node:path");
const source="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/📏️lines/🦀️.rs";
const original=fs.readFileSync(source,"utf8");
const start=original.indexOf("fn declarations("), end=original.indexOf("\n/// 🚶",start);
if(start<0 || end<0 || !original.includes("fn closure(entry: &Path)")) throw Error("source anchor drift");
const replacement=String.raw`fn declarations(text: &str) -> Vec<(Vec<String>, String, Option<String>)> {
    let (tokens, mut inline, mut found, mut path) = (tokens(text), Vec::<Option<String>>::new(), Vec::new(), None);
    for at in 0..tokens.len() {
        match &tokens[at] {
            Token::Mark('{') => {
                let name = match (at.checked_sub(2).and_then(|back| tokens.get(back)), tokens.get(at.wrapping_sub(1))) {
                    (Some(Token::Word(keyword)), Some(Token::Word(name))) if keyword == "mod" => Some(path.take().unwrap_or_else(|| name.clone())),
                    _ => None,
                };
                inline.push(name);
            },
            Token::Mark('}') => { inline.pop(); },
            Token::Word(keyword) if keyword == "path" && tokens.get(at + 1) == Some(&Token::Mark('=')) => if let Some(Token::Text(value)) = tokens.get(at + 2) { path = Some(value.clone()); },
            Token::Word(keyword) if keyword == "mod" => if let (Some(Token::Word(name)), Some(Token::Mark(';'))) = (tokens.get(at + 1), tokens.get(at + 2)) {
                found.push((inline.iter().flatten().cloned().collect(), name.clone(), path.take()));
            },
            _ => {}
        }
    }
    found
}

fn newlines(bytes: &[u8]) -> u64 { bytes.iter().filter(|&&byte| byte == b'\n').count() as u64 }

fn closure(entry: &Path) -> Option<u64> {
    let (mut counted, mut visited, mut queue, mut lines) = (HashSet::new(), HashSet::new(), vec![(entry.to_path_buf(), true)], 0);
    while let Some((file, direct)) = queue.pop() {
        let file = std::fs::canonicalize(file).ok()?;
        let name = file.file_name()?.to_str()?;
        let parent = file.parent()?;
        let own = if direct || name == "mod.rs" { parent.to_path_buf() } else { parent.join(name.trim_end_matches(".rs")) };
        if !visited.insert((file.clone(), own.clone())) { continue; }
        let bytes = std::fs::read(&file).ok()?;
        if counted.insert(file.clone()) { lines += newlines(&bytes); }
        for (inline, module, mounted) in declarations(&String::from_utf8_lossy(&bytes)) {
            let below = inline.iter().fold(own.clone(), |base, part| base.join(part));
            match mounted {
                Some(mounted) => queue.push((below.join(mounted), true)),
                None => {
                    let found: Vec<PathBuf> = [below.join(format!("{module}.rs")), below.join(&module).join("mod.rs")].into_iter().filter(|candidate| candidate.is_file()).collect();
                    if found.len() != 1 { return None; }
                    queue.push((found.into_iter().next()?, false));
                }
            }
        }
    }
    Some(lines)
}
`;
const out=path.join(__dirname,"🗑️generated","broker-source-counter-candidate.rs");
fs.mkdirSync(path.dirname(out),{recursive:true});
fs.writeFileSync(out,original.slice(0,start)+replacement+original.slice(end));
console.log(out);
