# Carves the retained import graph and interpreted streams of the PDF byte reader into their own crate (one-shot).
import os, re, glob
root = os.getcwd()
base = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base"
graph = base + "/🔨️modules/🔗️xref/📥️retained-graph"
imp = base + "/🚪️io/📥️import"
crate = graph + "/📦️packages/🦀️rust"
donor = base + "/🧬️schema/🧬️mutations/🪄️replace-page/🧪️tests/🔬️unit/📦️packages/🦀️rust"
name = "semio-s-artifact-stdio-pdf-import-graph"
ident = name.replace("-", "_")

def read(p):
    return open(p, encoding="utf-8").read()

def write(p, s):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    open(p, "w", encoding="utf-8").write(s)

def once(s, old, new):
    assert s.count(old) == 1, (old, s.count(old))
    return s.replace(old, new)

donor_toml = read(donor + "/Cargo.toml")
def dep(n, testkit=False, extra=None):
    line = re.search(r"^%s = (.*)$" % re.escape(n), donor_toml, re.M).group(1)
    m = re.search(r'path = "([^"]+)"', line)
    if not m:
        return "%s = %s" % (n, line)
    target = os.path.normpath(os.path.join(donor, m.group(1)))
    suffix = ', features = ["testkit"]' if testkit else ""
    return '%s = { path = "%s"%s }' % (n, os.path.relpath(target, crate), suffix)

pdf = ["semio-s-artifact-stdio-pdf-" + n for n in ("model", "snapshot-2", "inferences", "graph-projection")]
toml = f'''[package]
workspace = "{os.path.relpath(".", crate)}"
name = "{name}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "Component crate of semio-s-artifact-stdio-pdf: retained import graph"

[package.metadata.semio]
role = "library"

[package.metadata.semio.carve]
owned = [
  "standards::v1_7::subsets::base::io::import::interpreted_streams",
  "standards::v1_7::subsets::base::io::import::interpreted_streams::tests",
  "standards::v1_7::subsets::base::io::import::retained_graph",
  "standards::v1_7::subsets::base::io::import::retained_graph::compressed_length",
  "standards::v1_7::subsets::base::io::import::retained_graph::compressed_length::tests",
  "standards::v1_7::subsets::base::io::import::retained_graph::tests",
]

[lints]
workspace = true

[lib]
path = "🦀️.rs"

[dependencies]
{dep("semio-framework-value")}
''' + "\n".join(dep(n) for n in pdf) + '''

[features]
testkit = [''' + ", ".join('"%s/testkit"' % n for n in pdf) + ''']

[dev-dependencies]
serde_json = { workspace = true }
''' + "\n".join(dep(n, True) for n in pdf) + "\n"
write(crate + "/Cargo.toml", toml)

rel = lambda p: os.path.relpath(p, crate)
sub = "semio_s_artifact_stdio_pdf_%s::standards::v1_7::subsets::base"
lib = f'''//! 📥️ Retained import graph of the PDF 1.7 byte reader, mounted at the module paths of `semio-s-artifact-stdio-pdf`.

#[path = "."]
pub mod standards {{
    #[path = "."]
    pub mod v1_7 {{
        #[path = "."]
        pub mod subsets {{
            #[path = "."]
            pub mod base {{
                #[path = "."]
                pub mod modules {{
                    pub use {sub % "inferences"}::modules::encryption;
                    pub use {sub % "inferences"}::modules::lexer;
                    pub use {sub % "graph_projection"}::modules::xref;
                }}
                #[path = "."]
                pub mod schema {{
                    pub use {sub % "snapshot_2"}::schema::snapshot;
                }}
                #[path = "."]
                pub mod io {{
                    pub use {sub % "model"}::io::error;
                    pub use {sub % "snapshot_2"}::io::text;
                    #[path = "."]
                    pub mod import {{
                        #[path = "{'../' * 7}{rel(imp)}/📖️interpreted-streams/🦀️.rs"]
                        pub mod interpreted_streams;
                        #[path = "{'../' * 7}{rel(graph)}/🦀️.rs"]
                        pub mod retained_graph;
                    }}
                }}
            }}
        }}
    }}
}}
'''
write(crate + "/🦀️.rs", lib)

p = graph + "/🦀️.rs"
s = read(p)
s = once(s, "super::super::protected_open::secret_refusal(&error)", "super::secret_refusal(&error)")
s = once(s, "use security::{AuthError, GraphSecurity};\n", '''use security::{AuthError, GraphSecurity};

/// 🔑️ Whether an engine error refuses the offered password.
pub fn secret_refusal(error: &crate::standards::v1_7::subsets::base::io::error::PdfEngineError) -> bool {
    matches!(error, crate::standards::v1_7::subsets::base::io::error::PdfEngineError::Unsupported(reason) if reason == "encrypted document: the password does not open it")
}
''')
if "/// " in s.split("pub(crate) fn admit_box")[0][-200:]:
    s = once(s, "pub(crate) fn admit_box", "pub fn admit_box")
else:
    s = once(s, "pub(crate) fn admit_box", "/// 📦️ Boxes a value through a fallible allocation.\npub fn admit_box")
write(p, s)

p = imp + "/🦀️.rs"
s = read(p)
s = once(s, '#[path = "../../🔨️modules/🔗️xref/📥️retained-graph/🦀️.rs"]\npub mod retained_graph;', f"pub use {ident}::standards::v1_7::subsets::base::io::import::{{interpreted_streams, retained_graph}};")
s = once(s, '#[path = "📖️interpreted-streams/🦀️.rs"]\npub mod interpreted_streams;\n\n', "")
s = once(s, '''    pub(super) fn secret_refusal(error: &PdfEngineError) -> bool {
        matches!(error, PdfEngineError::Unsupported(reason) if reason == "encrypted document: the password does not open it")
    }

''', "")
s = once(s, "    use crate::standards::v1_7::subsets::base::io::error::PdfEngineError;\n", "")
assert s.count("protected_open::secret_refusal(&error)") == 1
s = s.replace("protected_open::secret_refusal(&error)", "retained_graph::secret_refusal(&error)")
write(p, s)

mirror_rel = None
for p in glob.glob("✏️s/🔌️plugins/🗄️stdio/**/📦️packages/🦀️rust/Cargo.toml", recursive=True):
    s = read(p)
    if p == crate + "/Cargo.toml" or not re.search(r'^name = "semio-s-artifact-stdio-pdf-mut-family-11"', s, re.M):
        continue
    here = os.path.dirname(p)
    s = s.replace("semio-s-artifact-stdio-pdf-inferences = ", '%s = { path = "%s" }\nsemio-s-artifact-stdio-pdf-inferences = ' % (name, os.path.relpath(crate, here)), 1)
    head, sep, tail = s.partition("[dev-dependencies]")
    tail = tail.replace("semio-s-artifact-stdio-pdf-inferences = ", '%s = { path = "%s", features = ["testkit"] }\nsemio-s-artifact-stdio-pdf-inferences = ' % (name, os.path.relpath(crate, here)), 1)
    s = head + sep + tail
    s = once(s, '"semio-s-artifact-stdio-pdf-inferences/testkit", ', '"semio-s-artifact-stdio-pdf-inferences/testkit", "%s/testkit", ' % name)
    for gone in ("retained_graph", "retained_graph::compressed_length", "retained_graph::compressed_length::tests", "retained_graph::tests"):
        s = once(s, '  "standards::v1_7::subsets::base::io::import::%s",\n' % gone, "")
    write(p, s)

p = "Cargo.toml"
s = read(p)
member = '"%s",' % donor
line = re.search(r"^( *)%s\n" % re.escape(member), s, re.M)
if line:
    s = s[:line.end()] + '%s"%s",\n' % (line.group(1), crate) + s[line.end():]
    write(p, s)
print("member listed" if line else "donor not a listed member")
