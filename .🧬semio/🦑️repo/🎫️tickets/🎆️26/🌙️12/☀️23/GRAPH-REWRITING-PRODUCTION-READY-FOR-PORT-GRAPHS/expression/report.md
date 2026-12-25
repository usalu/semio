# 🔤️ Expression language: report

## Built

Crate `semio-s-trinity-rewriting-expression` in `♻️rewriting/🔨️modules/🔤️expression-language`, added to the members of `♻️rewriting/Cargo.toml`. Runtime dependency: the engine crate only. Dev dependencies: `serde_json`, `semio-framework-value`.

- Total lexer with byte spans, precedence parser with an explicit stack (no recursion), canonical printer, formatting-preserving `rename`, `suggest`, `tokens`.
- `var.port.property`, `degree(var)`, `sin`, `cos`.
- Grammar `🧫️vectors/📜️.ebnf`, vectors `🧫️vectors/🔣️.json`, tests `🧪️tests/🦀️.rs`, oracle `🧪️tests/🔮️oracle/🐍️.py` (lark).

## Run

In a virtual environment outside the repository (`pip install lark`, lark 1.3.1, Python 3.9.6):

```sh
python "🧪️tests/🔮️oracle/🐍️.py" --write
python "🧪️tests/🔮️oracle/🐍️.py"
```

Result: `oracle: 87 trees, 221 pairs, 96 values, 90 errors agree`. The oracle also produced the same trees as `conformance/expressions/syntax.json` for all its accept cases, after folding negated number literals (below).

The sections `trees`, `pairs` and `values` come from the oracle. The other sections (error codes and spans, printing, rename, tokens, suggestions) are hand-written; the oracle only confirms that the error texts are refused (except limit codes).

## Not verified

- **Nothing was compiled or run in Rust.** The coordinator runs `sh T/one-cargo.sh sh T/expression/build.sh`. "Compiles without warnings and tests pass" is open.
- The `values` tests assume the engine accepts a condition reading an undeclared port (`a.p.k`).

## For others

- `suggest::Variable` has a new field `ports`; the editor's `fn scope` in `✏️editor/🧮️expression-editor/🦀️.rs` builds it as a struct literal and needs that field.
- `conformance/expressions/syntax.json` expects `x.a - -1` as `negate(1)`. The crate reads `-1` as a literal, which `parse(print(e)) == e` needs for negative literals. The Rust test normalises this one difference.
- The conformance tests read the suite from this ticket folder.
- `semio-s-trinity-rewriting-expression` has no `[workspace.dependencies]` entry; consumers use path dependencies, as they do for the engine.
- `🔨️modules/🔌️rule-text` is an older stand-in reader of the same text, owned by another session; it should be replaced by `parse`.
