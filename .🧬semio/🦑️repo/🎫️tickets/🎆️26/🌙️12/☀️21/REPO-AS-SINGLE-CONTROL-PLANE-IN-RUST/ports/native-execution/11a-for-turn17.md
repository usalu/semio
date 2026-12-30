# 11a, Rust producer half (for turn 17's owner)

`11a-relative-commands.patch` makes the TypeScript producer name an owner wrapper's script from the working directory. The Rust producer (`native::bind`, used by `targets.rs::wrap_owner_command`) still writes the absolute path. These lines are the other half. Nothing in turn 17's files was edited.

## Not `{workspaceRoot}/…`

The token was the plan. Nx refuses it: `resolveNxTokensInOptions` (nx 23.2.0, `target-merging.js`) accepts `{workspaceRoot}` only at the very start of an option string and throws otherwise, and here it would stand in the middle of `command`. A path from the working directory is the same in every checkout, needs no expansion by any reader, and `repo` resolves it as it already does for authored commands.

## `🏭️native-producer/native.rs`, after `bind`

```rust
/// 🧳️ A bound command with its script named from the working directory, the same text in every checkout.
pub fn portable(command: &str, workspace: &str, directory: &str, project: &str) -> Result<String, String> {
    let bound = bind(command, workspace, directory, project)?;
    let mut words = literal_tokens(command)?;
    if let Some(at) = bound.script.as_ref().and_then(|script| bound.tokens.iter().position(|word| word == script)) {
        words[at] = portable_word(&words[at], workspace, directory, project);
    }
    Ok(words.into_iter().map(|word| Value::String(word).to_string()).collect::<Vec<_>>().join(" "))
}

/// ✏️ One script word: a word with a root token or an absolute path is rewritten from the working directory, every other word stays.
fn portable_word(word: &str, workspace: &str, directory: &str, project: &str) -> String {
    let expand = |value: &str| value.replace("{workspaceRoot}", workspace).replace("{projectRoot}", project);
    let expanded = expand(word);
    if expanded == word && !Path::new(word).is_absolute() { return word.replace('\\', "/"); }
    let cwd = resolve(workspace, &expand(directory));
    let target = resolve(&cwd, &expanded);
    let from: Vec<&str> = cwd.split('/').filter(|part| !part.is_empty()).collect();
    let to: Vec<&str> = target.split('/').filter(|part| !part.is_empty()).collect();
    let shared = from.iter().zip(&to).take_while(|(left, right)| left == right).count();
    let local = std::iter::repeat_n("..", from.len() - shared).chain(to[shared..].iter().copied()).collect::<Vec<_>>().join("/");
    if local.starts_with("../") { local } else { format!("./{local}") }
}
```

## `🏭️native-producer/native.rs`, in `mod tests`

```rust
    #[test]
    fn an_owner_command_is_the_same_text_in_every_checkout() {
        let corpus: Value = serde_json::from_str(include_str!("../../📤️arguments/🧪️tests/🧳️two-checkouts/🔣️.json")).unwrap();
        for row in corpus["scripts"].as_array().unwrap() {
            let directory = row["cwd"].as_str().unwrap_or_else(|| corpus["workingDirectory"].as_str().unwrap());
            let text = |workspace: &str| portable(row["authored"].as_str().unwrap(), workspace, directory, corpus["projectRoot"].as_str().unwrap()).unwrap();
            assert_eq!(text("/checkouts/first"), text("/other/place/second"), "{row}");
            assert!(literal_tokens(&text("/checkouts/first")).unwrap().iter().any(|word| word == row["word"].as_str().unwrap()), "{row}");
        }
    }
```

The case file comes with `11a-relative-commands.patch`; add the test only once that patch is applied.

## `🏭️native-producer/targets.rs`, `wrap_owner_command`

Replace

```rust
    let bound = native::bind(&command, owner.workspace, &cwd, owner.root)?;
```

with

```rust
    let bound = native::portable(&command, owner.workspace, &cwd, owner.root)?;
```

then `literal_tokens(&bound.command)` with `literal_tokens(&bound)`, and the last format argument `bound.command` with `bound`. `bind` and its test stay as they are.

## Order

The TypeScript half must **not** go live before this. With only one half in, `compare-producers.py` reports `targets.<name>.options.command` / `execution.nativeOwnerCommand` for every owner-wrapped target: absolute on one side, relative on the other, the same script. Apply both in one step, then compare. The other direction is the same case, so neither half goes alone.

Nothing here was compiled. Not handled, as before: `resolve` treats only a leading `/` as absolute, so a `{workspaceRoot}` token on native Windows is already wrong in `bind`.

The Rust producer has no counterpart of the process-context wrapper (`owner-command --cwd`), so its second TypeScript producer has no Rust line.
