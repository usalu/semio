from pathlib import Path

ticket = Path(__file__).resolve().parent
stage = ticket / "🗑️generated"
out = stage / "store-array-vacant-inline-flush"
out.mkdir(parents=True, exist_ok=True)
base = (stage / "store-array-vacant-inline-backlog/fixture.rs").read_text().split("fn through_backlog(", 1)[0]
for name in ("cells-mounted.rs", "probe-mounted.rs"):
    base = base.replace('include!("' + name + '")', 'include!("' + str(stage / "store-array-vacant-inline-backlog" / name) + '")')
base = base.replace("extern crate self as semio_framework_value;", "extern crate self as semio_framework_value;extern crate self as semio_framework_value_control_contract;extern crate self as semio_framework_value_original_vector;")
base = base.replace("pub mod retirement {use super::*;", "pub mod retirement {use super::*;pub use crate::RetireOwned;")
base += '#[path="' + str(stage / "store-array-sparse-insert/merge.rs") + '"] mod merge;\n'
base += '#[path="' + str(stage / "store-array-sparse-flush/flush.rs") + '"] mod flush;\n'
native = Path("🧰️framework/🔨️modules/🌱️value/♻️retirement/📋️original-vector/🦀️.rs").read_text()
methods = ("constructor_demand", "admit_into", "remaining", "next_take_demand", "take_front_into")
mounted = [next(line for line in native.splitlines() if f" pub fn {name}" in line) for name in methods]
allocation = Path("🧰️framework/🔨️modules/🌱️value/🛬️decode/🏭️construction/📦️backing/🦀️.rs").read_text()
start = allocation.index("pub fn allocate_empty_vec")
end = allocation.index("\n}", start) + 2
copy = (stage / "store-array-forward-copy/copy.rs").read_text()
start_copy = copy.index("    pub(super) fn worksheet(")
end_copy = copy.index("    /// 📬 Transfers", start_copy)
base += (out / "support.rs").read_text()
base += "\nimpl<T: RetireOwned> OriginalVectorCursor<T> {\n" + "\n".join(mounted) + "\n}\n"
base += "\npub mod native_decoding {use super::*;fn invalid(s:&'static str)->ValueError{ValueError::invariant(s)}\n" + allocation[start:end] + "\n}\n"
base += '''
mod array_forward_copy {
 use super::*;
 type Node<'a>=RetainedCloneRef<'a,XmlNode>;
 #[derive(Clone,Copy)] struct Binding { original:(u64,usize,usize,usize) }
 pub(super) struct ForwardWorksheetCopy {closing:bool,frozen:bool,active:Option<()>,value:Option<XmlNode>,binding:Option<Binding>}
 fn invalid()->ValueError{ValueError::invariant("copy")}
 impl ForwardWorksheetCopy {
  fn authenticate(&self,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{if effect.issuer==7{Ok(())}else{Err(invalid())}}
''' + copy[start_copy:end_copy] + "}\n}\n"
base += (out / "law.rs").read_text()
(out / "fixture.rs").write_text(base)
