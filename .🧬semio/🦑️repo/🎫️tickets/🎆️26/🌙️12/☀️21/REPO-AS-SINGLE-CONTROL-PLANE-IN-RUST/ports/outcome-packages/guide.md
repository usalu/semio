# 🧭️ How a package is converted

Read first: `CLAUDE.md`, `../../agent-rules.md`, `../command-contract/errors.md` (rule and recipe), then this file, which wins where they differ.

`W` = `/private/tmp/claude-501/s/593184608116/scratchpad/tree` (the only place you write source), `M` = `W/🧰️framework/🛍️products/🦑️repo/🔨️modules`, `O` = `M/⌨️cli/🚥️outcome`.
`W` holds the state after turns 5 to 20. The live tree below `/Users/ueli/Documents/semio` is read only for you.

## What the outcome crate gives you
The recipe in `errors.md` hands a table function to every edge. That is replaced: a fault carries its own table.
- In the crate: `static FAULTS: Phrases = Phrases::new(include_str!("📖️texts/🔣️.json"));`, then `FAULTS.fault("<area>.<crate>.<condition>").with("name", value)`. The code is always written out as a literal in the source (an oracle checks that every row is used). Format of the file: `O/🧬️schema/📖️faults.json`. If the crate already has a `📖️texts/🔣️.json`, add `"version": 1` and the key `faults` there.
- `Fault::internal(code, detail)` for a defect of repo itself; no row.
- Edges: `fault.say(voice)`, `fault.text("en" | "de")`, `fault.outcome()` (`.exit()` for the number). No table and no crate name needed.
- `Fault` is an `Error`: an `io::Result` function returns `Err(FAULTS.fault(…).into())` (kind `Other`) or `io::Error::new(kind, fault)` when callers look at the kind. At the edge `io_text(&error, language)` gives the sentence or the text of the operating system. `{error}` of a fault prints "English / Deutsch": never wrong, but an edge that knows the language uses it.
- Example: `M/📚️library/🏃️process/🦀️cargo/🛤️native/🧾️receipts` with its edges in `M/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs`.

## Work for every crate
1. Find every sentence of the crate, not only the listed lines: `Err("…")`, `Err(format!(…))`, `ok_or(…)`, `map_err(…)`, `io::Error::other("…")`, `bail`, printed lines, and `format!("en / de")` pairs glued together. Every `Result<_, String>` that carries a sentence becomes `Result<_, Fault>`.
2. Follow every caller up to where a person, an agent or a machine result sees it, in all crates (`grep` for the function names). Every such edge speaks through `fault.say(voice)` or `fault.text(language)` / `io_text`, and uses `fault.outcome()` where it decides an exit. Error types of the crate that wrap a message (`TicketError`, `HandlerError`, …) carry the `Fault`, not its rendered text.
3. Machine results that carry a message carry it as they do now in structure; where a structure has one text field, it gets the text in the request's language, both languages when none was chosen.
4. Code that decides something by comparing sentence text compares `fault.code` instead.
5. A sentence that already goes through `.say("English", "Deutsch")` at a command edge is finished; one-off sentences written directly at a command edge may use that form.
6. Tests: update those that compare old sentences (Rust, TypeScript, Python; look for the English text in the whole of `M`). Every converted crate gets `🧪️tests/🩹️faults.json` (`{"version":1,"cases":[{"name","code","outcome","values","en","de", …input}]}`) with cases a person can really reach, and a Rust test that produces each fault from its input and compares code, outcome and both texts. The oracle `O/🧪️tests/🐍️.py` renders all these files with Python, so no Python file per crate.
7. Dependencies: add `semio-framework-repo-outcome = { path = "…" }` to the manifest. Leave `Cargo.lock` alone; it is done centrally. No dependency cycles: the outcome crate depends only on the runtime language crate and `serde_json`.

## Wording
- Say what happened, with the path, name or limit in question, and what the reader can do, when there is something to do. No blame, no jargon where a plain word exists, no "must be required" noun chains.
- German is written as German, with the same content; „Datei", „Ordner", „Schalter", „Arbeitskopie", „Replik". Identifiers, commands and field names stay as typed. Real umlauts. Both languages use the same `{names}`.
- One code per condition. A reachable condition gets a sentence; only a defect of repo itself is `Fault::internal`.
- `outcome`: wrong input on the command line `usage`; a rule or guard forbids it `refused`; missing platform, tool, file of the environment `unavailable`; try again later `deferred`; everything else `failed`.

## Files
- Inside the crates of your package you edit directly. Every change outside them goes through `edge.py` (its first line says how), also manifests and tests of other crates; never edit such a file by hand. Another agent may be working in it: keep the replacement small and re-read just before.
- No comments inside definitions, docstrings start with an emoji, no compatibility layers, no half-converted crate. New paths stay within 256 characters.
- After a crate: `rustfmt --edition 2024 --check` only to see that every changed file parses (its style differences do not matter; never let it rewrite a file); `python3 -I O/🧪️tests/🐍️.py --law` has to pass its cases and show no finding of the crate.
- No build, no test run, no download, no git command, no process above 500 MB. Do not run `--shrink`.
- You do not start other agents.

## Report
Per crate: places before and after, edges changed, tests changed, conditions declared internal, and every spot whose types you could not settle by reading. Write it to `<package>.md` beside this file and answer with ten lines at most. Say plainly what is not done.
