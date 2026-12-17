from pathlib import Path

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
out = generated / "store-array-vacant-inline-plain"
fixture = (generated / "store-array-vacant-numeric" / "fixture.rs").read_text()
fixture = fixture[:fixture.index("mod names {")]
fixture = fixture.replace("Boolean(bool),Empty", "Boolean(bool),InlineString(String),Empty")
fixture = fixture.replace("pub mod vocabulary{pub mod array_anchor_lexemes{pub use crate::anchor::*;}}", "")
fixture += '\n#[path="' + str(out / "inline.rs") + '"] mod inline;\n'
root = Path.cwd()
codec = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/🔤️escaped-text/🦀️.rs"
fixture += '#[path="' + str(codec) + '"] mod canonical_text;\n'
fixture += (out / "laws.rs").read_text()
(out / "fixture.rs").write_text(fixture)
