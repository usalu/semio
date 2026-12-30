# Carves the CFF outline reader out of the PDF fonts crate into its own crate (one-shot).
import os, re, subprocess, sys
base = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base"
fonts = base + "/🔨️modules/🔤️fonts"
donor = fonts + "/📦️packages/🦀️rust"
crate = fonts + "/✒️cff/📦️packages/🦀️rust"
name = "semio-s-artifact-stdio-pdf-cff"

def read(p):
    return open(p, encoding="utf-8").read()

def write(p, s):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    open(p, "w", encoding="utf-8").write(s)

def once(s, old, new):
    assert s.count(old) == 1, (old, s.count(old))
    return s.replace(old, new)

donor_toml = read(donor + "/Cargo.toml")
def dep(n, testkit=False):
    path = re.search(r'^%s = \{ path = "([^"]+)"' % re.escape(n), donor_toml, re.M).group(1)
    suffix = ', features = ["testkit"]' if testkit else ""
    return '%s = { path = "%s"%s }' % (n, os.path.relpath(os.path.join(donor, path), crate), suffix)

deps = ["semio-s-artifact-stdio-pdf-" + n for n in ("model", "tables")]
write(crate + "/Cargo.toml", f'''[package]
workspace = "{os.path.relpath(".", crate)}"
name = "{name}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "Component crate of semio-s-artifact-stdio-pdf: CFF outlines"

[package.metadata.semio]
role = "library"

[package.metadata.semio.carve]
owned = [
  "standards::v1_7::subsets::base::modules::fonts::cff",
  "standards::v1_7::subsets::base::modules::fonts::cff::tests",
]

[lints]
workspace = true

[lib]
path = "🦀️.rs"

[dependencies]
''' + "\n".join(dep(n) for n in deps) + '''

[features]
testkit = [''' + ", ".join('"%s/testkit"' % n for n in deps) + ''']

[dev-dependencies]
serde_json = { workspace = true }
''' + "\n".join(dep(n, True) for n in deps) + "\n")

sub = "semio_s_artifact_stdio_pdf_%s::standards::v1_7::subsets::base::modules::fonts"
write(crate + "/🦀️.rs", f'''//! ✒️ CFF outline reader of the PDF 1.7 fonts, mounted at the module paths of `semio-s-artifact-stdio-pdf`.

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
                    #[path = "."]
                    pub mod fonts {{
                        pub use {sub % "model"}::truetype;
                        pub use {sub % "tables"}::tables::STANDARD_ENCODING;
                        #[path = "../../🦀️.rs"]
                        pub mod cff;
                    }}
                }}
            }}
        }}
    }}
}}
''')

p = fonts + "/🦀️.rs"
s = read(p)
s = once(s, '#[path = "✒️cff/🦀️.rs"]\nmod cff;\n', "use semio_s_artifact_stdio_pdf_cff::standards::v1_7::subsets::base::modules::fonts::cff;\n")
write(p, s)

p = donor + "/Cargo.toml"
s = donor_toml
link = '%s = { path = "%s"%%s }\n' % (name, os.path.relpath(crate, donor))
s = once(s, "[dependencies]\n", "[dependencies]\n" + link % "")
s = once(s, "[dev-dependencies]\n", "[dev-dependencies]\n" + link % ', features = ["testkit"]')
s = once(s, "testkit = [", 'testkit = ["%s/testkit", ' % name)
s = once(s, '  "standards::v1_7::subsets::base::modules::fonts::cff",\n', "")
s = once(s, '  "standards::v1_7::subsets::base::modules::fonts::cff::tests",\n', "")
write(p, s)
subprocess.run([sys.executable, "/private/tmp/claude-501/s/630596217740/scratchpad/lp-owner.py", "semio-s-artifact-stdio-pdf-mut-family-11", name, crate], check=True)
