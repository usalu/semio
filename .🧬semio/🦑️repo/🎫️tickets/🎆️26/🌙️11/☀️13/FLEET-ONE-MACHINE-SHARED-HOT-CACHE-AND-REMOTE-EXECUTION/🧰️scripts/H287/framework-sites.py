import sys, os
sys.path.insert(0, os.path.dirname(__file__))
import stage as S
ST = sys.argv[1]
S.init(ST, "H287-no-baked-manifest-directory", "H287", "No absolute manifest directory is baked into any non-test unit: proc-macro producers, derive output, renderer assets, repo root lookups, test-support roots and example checks resolve their checkout at run time", [])
RT = 'std::env::var_os("CARGO_MANIFEST_DIR")'
def edit(rel, pairs):
    S.add(ST, rel)
    p = os.path.join(ST, "tree", rel)
    s = open(p).read()
    for old, new, *count in pairs:
        n = count[0] if count else 1
        assert s.count(old) == n, (rel, old[:60], s.count(old))
        s = s.replace(old, new)
    open(p, "w").write(s)
G = "🧰️framework/"
P = "✏️s/🔌️plugins/"
# bim checks
edit(P+"🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🧰️checks/🦀️.rs", [
 ('fn subset_path(relative: &str) -> PathBuf {\n    Path::new(env!("CARGO_MANIFEST_DIR")).join(', '/// 📂️ The manifest directory of the crate whose tests run these checks, read at run time from the environment cargo gives a test (no absolute path of the compiling machine is baked into the unit).\nfn manifest_dir() -> PathBuf {\n    PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets the manifest directory when it runs the checks"))\n}\n\nfn subset_path(relative: &str) -> PathBuf {\n    manifest_dir().join('),
 ('let mut dir = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();', 'let mut dir = manifest_dir();')])
# masonry constants
base = P+"📕️norm/🗿️artifacts/🪨️en1996/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/"
for sub, old, new in [("⚖️masonry", "SOURCE_ROOT", "SOURCE_FILE"), ("📇️masonry-catalogue", "CATALOGUE_SOURCE_ROOT", "CATALOGUE_SOURCE_FILE"), ("📐️masonry-formulas", "FORMULAS_SOURCE_ROOT", "FORMULAS_SOURCE_FILE")]:
    edit(base+sub+"/🦀️.rs", [(f'pub const {old}: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");', f'pub const {new}: &str = file!();')])
edit(base+"🧪️tests/📇️catalogue/🦀️.rs", [
 ('use crate::checks::masonry::{CATALOGUE_SOURCE_ROOT, FORMULAS_SOURCE_ROOT, SOURCE_ROOT};\n    let mut stack: Vec<std::path::PathBuf> = [SOURCE_ROOT, CATALOGUE_SOURCE_ROOT, FORMULAS_SOURCE_ROOT].into_iter().map(std::path::PathBuf::from).collect();',
  'use crate::checks::masonry::{CATALOGUE_SOURCE_FILE, FORMULAS_SOURCE_FILE, SOURCE_FILE};\n    let here = std::env::current_dir().expect("working directory");\n    let mut stack: Vec<std::path::PathBuf> = [SOURCE_FILE, CATALOGUE_SOURCE_FILE, FORMULAS_SOURCE_FILE].into_iter().map(|file| here.ancestors().map(|directory| directory.join(file)).find(|path| path.is_file()).expect("the source file lies below the working directory").parent().expect("source directory").to_path_buf()).collect();')])
# regenerate bin
edit(P+"📕️norm/🗿️artifacts/🪨️en1996/📦️packages/🦀️rust/bins/regenerate_example_assets.rs", [
 ('std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))', 'std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo run sets the manifest directory"))')])
# ifc fixture
edit(P+"🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/🦀️.rs", [
 ('std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"),"/../../",$path)).unwrap()', 'std::fs::read_to_string(std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets the manifest directory when it runs a test")).join("../../").join($path)).unwrap()')])
# pdf ledgers
LED = ('std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))', 'std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets the manifest directory when it runs a test"))')
pdf = P+"🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/"
edit(pdf+"🔨️modules/🔗️xref/📥️retained-graph/🦀️.rs", [LED])
edit(pdf+"🚪️io/📥️import/🔁️controlled/🦀️.rs", [LED])
# hub admin dir
edit("🌎️hub/🏗️bootstrap/🦀️.rs", [
 ('unwrap_or_else(|_| std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../🔨️modules/🛡️admin/📦️packages/🟦️typescript/📤️dist")));',
  'unwrap_or_else(|_| default_admin_directory());')])
# mcp + run: repo root from runtime starts
for rel, err in [(G+"🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧭️plugin-paths-and-descriptor/🦀️.rs", True), (G+"🛍️products/💻️os/🔨️modules/🏃️run/🏗️bootstrap/🦀️.rs", False)]:
    S.add(ST, rel)
