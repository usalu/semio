"""One-off removal of the `edit-lhs`/`edit-rhs` leaves and the narrows crate; its io owner moves to operations."""
import os, re, shutil, glob, sys
R = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/"
ANY = R + "🏅️standards/🔖️1/🪆️subsets/✳️any/"

def edit(path, fn):
    text = open(path).read()
    open(path, "w").write(fn(text))

io = ANY + "🚪️io/🦀️.rs"
edit(io, lambda t: re.sub(r'#\[path = "(💾️binary|📝️text)/🦀️\.rs"\]\npub mod (binary|text);\n\n?', "", t))
for shim in ("💾️binary/🦀️.rs", "📝️text/🦀️.rs"):
    os.remove(ANY + "🚪️io/" + shim)

op = ANY + "🧬️schema/⚙️operations/📦️packages/🦀️rust/🪞️mirror/🦀️.rs"
C = "semio_s_artifact_trinity_rewriting_"
def operations(t):
    t = t.replace('''                pub mod io {
                    #[path = "."]
                    pub mod binary {
''', f'''                pub mod io {{
                    #[path = "../../../../../🚪️io/🦀️.rs"]
                    mod component;
                    pub use component::*;
                    #[path = "."]
                    pub mod import {{
                        #[path = "."]
                        pub mod deserializers {{
                            #[path = "."]
                            pub mod artifacts {{
                                pub use {C}schema::standards::v1::subsets::any::io::import::deserializers::artifacts::{{json, txt}};
                            }}
                        }}
                    }}
                    #[path = "."]
                    pub mod export {{
                        #[path = "."]
                        pub mod serializers {{
                            #[path = "."]
                            pub mod artifacts {{
                                pub use {C}mut_any::standards::v1::subsets::any::io::export::serializers::artifacts::{{json, txt}};
                            }}
                        }}
                    }}
                    #[path = "."]
                    pub mod binary {{
                        pub use {C}inferences::standards::v1::subsets::any::io::binary::snapshot;
''')
    t = t.replace('''                    pub mod operations {
                        #[path = "../../../🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
''', '''                    pub mod operations {
                        #[path = "../../../🦀️.rs"]
                        mod component;
                        pub use component::*;
                        #[cfg(test)]
                        #[path = "../../../🧪️tests/🧭️vectors/🦀️.rs"]
                        mod vector_tests;
                    }
''')
    t = re.sub(r'\n\s*#\[cfg\(test\)\]\n\s*#\[path = "[^"]*🖼️edit-working-graph/🧪️tests/🕸️swaps/🦀️\.rs"\]\n\s*pub mod tests_swaps_in_a_two_node_before_graph;', "", t)
    return t
edit(op, operations)

for directory in ["👈️edit-lhs", "👉️edit-rhs"]:
    shutil.rmtree(ANY + "🧬️schema/🧬️mutations/" + directory)
    for lane in ("📝️text", "💾️binary"):
        shutil.rmtree(ANY + f"🚪️io/{lane}/🧬️mutations/{directory}")
for tests in glob.glob(ANY + "🧬️schema/🧬️mutations/*/🧪️tests"):
    if "🔬️structural-correspondence" not in os.listdir(tests):
        shutil.rmtree(tests)

manifests = [R + "Cargo.toml", R + "📦️packages/🦀️rust/Cargo.toml", R + "🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml", ANY + "✏️editor/📦️packages/🦀️rust/Cargo.toml"]
for path in manifests:
    def clean(t):
        t = "".join(line for line in t.splitlines(True) if not re.match(r'\s*semio-s-artifact-trinity-rewriting-tests-narrows-lhs\s*=', line) and "👈️narrows/📦️packages" not in line.split("=")[0])
        t = t.replace(', "semio-s-artifact-trinity-rewriting-tests-narrows-lhs/testkit"', "")
        t = t.replace('    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/👈️edit-lhs/🧪️tests/👈️narrows/📦️packages/🦀️rust",\n', "")
        return t
    edit(path, clean)
