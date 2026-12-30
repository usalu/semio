# Carves the retained array-anchor vocabulary out of the SpreadsheetML vocabulary crate (one-shot).
import os, re, subprocess, sys
base = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema"
voc = base + "/🗣️vocabulary"
donor = voc + "/📦️packages/🦀️rust"
crate = voc + "/🧮️array-anchor/📦️packages/🦀️rust"
name = "semio-s-artifact-stdio-xlsx-base-array-anchor"
ident = name.replace("-", "_")
modules = ["array_anchor", "array_anchor_lexemes", "array_anchor_backing", "array_anchor_funding", "array_anchor_input"]

def read(p):
    return open(p, encoding="utf-8").read()

def write(p, s):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    open(p, "w", encoding="utf-8").write(s)

def once(s, old, new):
    assert s.count(old) == 1, (p, old, s.count(old))
    return s.replace(old, new)

p = voc + "/🦀️.rs"
s = read(p)
start = s.index('#[path = "🧮️array-anchor/🦀️.rs"]')
end = s.index("pub mod array_anchor_input;\n") + len("pub mod array_anchor_input;\n")
block = s[start:end]
assert block.count("#[path") == 5
s = s[:start] + s[end:]
s = once(s, "\nfn column_letter_in(", "\n/// 🔠️ Writes the column letters of a zero-based index into a fixed buffer.\npub fn column_letter_in(")
write(p, s)

p = voc + "/array-anchor-lexemes.rs"
write(p, once(read(p), "use super::{XLSX_MAX_COLUMN, XLSX_MAX_ROW, column_letter_in, qualified_names::WorksheetQualifiedNameCursor};", "use semio_s_artifact_stdio_xlsx_base_vocabulary::{XLSX_MAX_COLUMN, XLSX_MAX_ROW, column_letter_in, WorksheetQualifiedNameCursor};"))

donor_toml = read(donor + "/Cargo.toml")
value = re.search(r'^semio-framework-value = \{ path = "([^"]+)"', donor_toml, re.M).group(1)
write(crate + "/Cargo.toml", f'''[package]
workspace = "{os.path.relpath(".", crate)}"
name = "{name}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "🧮️ Retained array-anchor vocabulary of SpreadsheetML."

[package.metadata.semio]
role = "artifact"

[lints]
workspace = true

[lib]
path = "🦀️.rs"

[dependencies]
semio-framework-value = {{ path = "{os.path.relpath(os.path.join(donor, value), crate)}" }}
semio-s-artifact-stdio-xlsx-base-vocabulary = {{ path = "{os.path.relpath(donor, crate)}" }}
semio-s-artifact-stdio-xml = {{ workspace = true }}
''')
mounts = block.replace('#[path = "🧮️array-anchor/', '#[path = "../../').replace('#[path = "array-anchor-', '#[path = "../../../array-anchor-')
write(crate + "/🦀️.rs", "//! 🧮️ Retained array-anchor vocabulary of SpreadsheetML.\n\n" + mounts)

for p in (base + "/📦️packages/🦀️rust/🦀️.rs", base + "/📸️snapshot/📦️packages/🦀️rust/🦀️.rs"):
    s = read(p)
    m = re.search(r"^( *)pub use semio_s_artifact_stdio_xlsx_base_vocabulary as vocabulary;\n", s, re.M)
    i = m.group(1)
    s = s[:m.start()] + f'''{i}pub mod vocabulary {{
{i}    pub use {ident}::{{{", ".join(modules)}}};
{i}    pub use semio_s_artifact_stdio_xlsx_base_vocabulary::*;
{i}}}
''' + s[m.end():]
    write(p, s)
    d = os.path.dirname(p)
    t = d + "/Cargo.toml"
    x = read(t)
    x = once(x, "[dependencies]\n", '[dependencies]\n%s = { path = "%s" }\n' % (name, os.path.relpath(crate, d)))
    write(t, x)
subprocess.run([sys.executable, "/private/tmp/claude-501/s/630596217740/scratchpad/lp-owner.py", "semio-s-artifact-stdio-xlsx-base-vocabulary", name, crate], check=True)
