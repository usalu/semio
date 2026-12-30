import pathlib,sqlite3,subprocess
root=pathlib.Path.cwd();ticket=root/".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
base=root/"🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress"
source=(base/"📄️blob-page/📥️session/🦀️.rs").read_text();start=source.index("Err(PagedListReservationFailure::Allocation{");end=source.index("}}\n  let demand=",start);arm=source[start:end]
receipt=(base/"🧾️receipt/🦀️.rs").read_text();receipt=receipt[receipt.index("pub(super) fn allocation_failure"):receipt.index("#[cfg(test)]")].replace("pub(super) fn","pub(crate) fn")
rows=[];db=sqlite3.connect(":memory:")
for line in (base/"🧪️tests/🧫️fixtures/🧾️receipt/🔣️.tsv").read_text().splitlines():
 if not line or line.startswith("#"):continue
 c,a,items=map(int,line.split("\t"));assert db.execute("select (?1 != 0 or ?2 != 0)",(c,a)).fetchone()[0]==items;rows.append((c,a,items))
checks="\n".join(f"{{let e=map({c},{a}).unwrap_err();assert_eq!((e.progress.copied_items,e.progress.copied_bytes,e.progress.retained_capacity_bytes,e.progress.released_bytes),({i},{c},{a},0),\"{c}/{a}\");}}" for c,a,i in rows)
rs="""#[derive(Default,Debug)] struct RetainedCloneProgress {copied_items:usize,copied_bytes:usize,retained_capacity_bytes:usize,released_bytes:usize}
#[derive(Debug)] struct ValueError{progress:RetainedCloneProgress} impl From<()> for ValueError{fn from(_:())->Self{Self{progress:Default::default()}}} impl ValueError{fn with_retained_progress(mut self,p:RetainedCloneProgress)->Self{self.progress=p;self}}
struct AllocError{allocated_bytes:usize} impl AllocError{fn refusal(&self){}}
enum PagedListReservationFailure{Allocation{error:AllocError,copied_bytes:usize},Other}
mod receipt {use super::RetainedCloneProgress;"""+receipt+"""}
fn map(copied_bytes:usize,allocated_bytes:usize)->Result<(),ValueError>{let failure=PagedListReservationFailure::Allocation{error:AllocError{allocated_bytes},copied_bytes};match Err::<(),_>(failure) {"""+arm+""",_=>unreachable!()}}
fn main(){"""+checks+"}"
out=ticket/"🗑️generated/blob-allocation-failure";out.mkdir(parents=True,exist_ok=True)
rustc="/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
subprocess.run([rustc,"--edition=2021","-Awarnings","-","-o",str(out/"check")],input=rs,text=True,check=True,timeout=12);subprocess.run([str(out/"check")],check=True,timeout=5);print(f"{len(rows)} allocation receipts match SQLite, actual source arm and shared helper; external types mocked")
