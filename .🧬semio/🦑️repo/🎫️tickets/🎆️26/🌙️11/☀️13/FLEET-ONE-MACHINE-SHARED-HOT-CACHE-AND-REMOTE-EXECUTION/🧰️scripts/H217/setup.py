import os, shutil, sys, re
SP = "/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad"
ROOT = "/Users/ueli/Documents/semio"
WS = SP + "/H217/ws"
STAGE = SP + "/H184/stage-A/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive"
FW = ROOT + "/🧰️framework/🔨️modules"
shutil.rmtree(WS, ignore_errors=True)
def w(p, t):
    os.makedirs(os.path.dirname(WS + "/" + p), exist_ok=True)
    open(WS + "/" + p, "w").write(t)
def manifest(src):
    t = open(src).read()
    t = re.sub(r'^workspace = .*\n', '', t, flags=re.M)
    t = t.replace("rust-version.workspace = true\n", "").replace("[lints]\nworkspace = true\n", "[lints]\nworkspace = true\n")
    return t
res = FW + "/🏃️process/📦️artifacts/🏗️native-build/📥️resources/🧮️compiler"
w("crates/resources/🦀️.rs", open(res + "/🦀️.rs").read())
w("crates/resources/📦️packages/🦀️rust/Cargo.toml", manifest(res + "/📦️packages/🦀️rust/Cargo.toml").replace("../../../../../../../🔏️hash/📦️packages/🦀️rust", "../../../hash/📦️packages/🦀️rust"))
h = FW + "/🔏️hash/📦️packages/🦀️rust"
w("crates/hash/📦️packages/🦀️rust/🦀️.rs", open(h + "/🦀️.rs").read())
hd = FW + "/🔏️hash"
w("crates/hash/🦀️.rs", open(hd + "/🦀️.rs").read())
shutil.copytree(hd + "/🧪️tests", WS + "/crates/hash/🧪️tests")
w("crates/hash/📦️packages/🦀️rust/Cargo.toml", manifest(h + "/Cargo.toml"))
src = open(STAGE + "/🔁️mutations-expansion/🦀️.rs").read()
a = src.index("/// 🧯️ Refuses an aggregate")
b = src.index("/// ", src.index("fn hot_identifiers"))
b = src.index("\n}\n", src.index("fn hot_identifiers")) + 3
call = src.index("    if attrs.retire_cold.is_none() {")
t = src.index("#[cfg(test)]\nmod retire_cold_laws")
body = src[a:b] + "\n" + src[t:]
w("crates/laws/m/🦀️.rs", "use syn::DeriveInput;\nuse super::MutationAggregateSourceAuthority;\n\n" + body.replace("fn require_retire_cold", "pub fn require_retire_cold"))
w("crates/laws/🧬️schema/🔣️retire-cold.json", open(STAGE + "/🧬️schema/🔣️retire-cold.json").read())
w("crates/laws/🧪️tests/🔬️retire-cold/🔣️.json", open(STAGE + "/🧪️tests/🔬️retire-cold/🔣️.json").read())
w("crates/laws/lib.rs", 'use semio_framework_native_build_compiler_resources as compiler_resources;\nuse std::path::PathBuf;\npub struct MutationAggregateSourceAuthority { pub mutation_root: PathBuf, pub source_path: PathBuf }\n#[path = "m/🦀️.rs"]\nmod m;\npub use m::require_retire_cold;\n')
dep = 'syn = { version = "2.0", features = ["full", "extra-traits", "visit", "visit-mut"] }\nquote = "1.0"\nproc-macro2 = "1.0"\nserde_json = "1.0"\n'
w("crates/laws/Cargo.toml", '[package]\nname = "h217-laws"\nversion = "0.1.0"\nedition = "2021"\n[lib]\npath = "lib.rs"\n[dependencies]\n' + dep + 'semio-framework-native-build-compiler-resources = { path = "../resources/📦️packages/🦀️rust" }\n')
w("crates/derive/Cargo.toml", '[package]\nname = "h217-derive"\nversion = "0.1.0"\nedition = "2021"\n[lib]\nproc-macro = true\npath = "lib.rs"\n[dependencies]\n' + dep + 'h217-laws = { path = "../laws" }\n')
w("crates/derive/lib.rs", '''use proc_macro::TokenStream;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(Mutations, attributes(mutations))]
pub fn derive_mutations(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let root = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("src");
    let authority = h217_laws::MutationAggregateSourceAuthority { mutation_root: root.join("leaves"), source_path: root.join("lib.rs") };
    let named = input.attrs.iter().any(|attr| attr.path().is_ident("mutations") && attr.to_token_stream_text().contains("retire_cold"));
    if !named {
        if let Err(error) = h217_laws::require_retire_cold(&input, &authority) { return error.to_compile_error().into(); }
    }
    TokenStream::new()
}

trait Text { fn to_token_stream_text(&self) -> String; }
impl Text for syn::Attribute { fn to_token_stream_text(&self) -> String { quote::ToTokens::to_token_stream(self).to_string() } }
''')
w("crates/derive/Cargo.toml", open(WS + "/crates/derive/Cargo.toml").read())
def fixture(name, leaf, attr, comment=""):
    w(f"fixtures/{name}/Cargo.toml", f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2021"\n[workspace]\n[dependencies]\nh217-derive = {{ path = "../../crates/derive" }}\n')
    w(f"fixtures/{name}/src/lib.rs", f'mod leaves;\nfn dispose(_: Agg) {{}}\n#[derive(h217_derive::Mutations)]\n{attr}\npub enum Agg {{ A }}\n')
    w(f"fixtures/{name}/src/leaves/mod.rs", "pub mod a;\n")
    w(f"fixtures/{name}/src/leaves/a/mod.rs", leaf)
hot = "pub struct Dictionary;\npub struct Holder { pub rows: Dictionary }\n"
cold = "pub struct Dictionary;\npub fn make() -> Dictionary { Dictionary }\npub struct Plain { pub n: u8 }\n"
fixture("pos-attr", hot, "#[mutations(retire_cold = dispose)]")
fixture("pos-no-hot", cold, "#[mutations(snapshot = X)]")
fixture("neg-missing", hot, "#[mutations(snapshot = X)]")
fixture("neg-bare", hot.replace("Dictionary", "OrderedMap"), "")
w("Cargo.toml", '[workspace]\nresolver = "2"\nmembers = ["crates/hash/📦️packages/🦀️rust", "crates/resources/📦️packages/🦀️rust", "crates/laws", "crates/derive"]\nexclude = ["fixtures"]\n\n[workspace.lints.rust]\nfuture_incompatible = { level = "warn", priority = -1 }\nrust_2018_idioms = { level = "warn", priority = -1 }\nunsafe_op_in_unsafe_fn = "warn"\nunused_lifetimes = "warn"\nunused_qualifications = "warn"\n\n[workspace.lints.clippy]\nall = { level = "warn", priority = -1 }\n')
w("crates/laws/examples/scan.rs", open(os.path.dirname(os.path.abspath(__file__)) + "/scan.rs").read())
print("ok", WS)

