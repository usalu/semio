"""🧪 Run the real receipt writer against the pinned job and value owners."""
import json
import os
from pathlib import Path
import subprocess
import sys

root = Path.cwd()
ticket = Path(__file__).parent
out = ticket / "🗑️generated"
out.mkdir(exist_ok=True)
build = Path(os.environ.get("SEMIO_PORTABLE_RUST_BUILD", "/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane/b/debug/build"))
fingerprint = build / "semio-s-artifact-block-3d-editor/02a8f9b84b76be8b/fingerprint/test-lib-semio_s_artifact_block_3d_editor.json"
deps = out / "value-deps"
deps.mkdir(exist_ok=True)
for artifact in build.glob("*/*/out/*"):
    if artifact.suffix in {".rlib", ".rmeta", ".dylib", ".so", ".dll", ".a"}:
        target = deps / artifact.name
        if not target.exists():
            target.symlink_to(artifact)
identities = {row[1]: row[3] for row in json.loads(fingerprint.read_text())["deps"]}
def library(package, crate):
    for path in (build / package).glob(f"*/*/lib{crate}-*.rlib"):
        if path.with_suffix(".rmeta").exists() and any(stamp.suffix == "" and len(stamp.read_text()) == 16 and int.from_bytes(bytes.fromhex(stamp.read_text()), "little") == identities[crate] for stamp in (path.parent.parent / "fingerprint").glob("lib-*")):
            return path
    raise FileNotFoundError(crate)

value = library("semio-framework-value", "semio_framework_value")
job = library("semio-framework-job", "semio_framework_job")
hash_lib = next((build / "semio-framework-hash").glob("*/*/libsemio_framework_hash-*.rlib"))
owner = (root / "🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/📦️receipt-writer/🦀️.rs").resolve()
fixture = json.loads((owner.parent.parent / "🧪️tests/🧫️fixtures/🔣️.json").read_text())
receipt = json.loads((owner.parent / "🧪️receipt.json").read_text())
cases = [(row["byteSize"], row["seed"], row["root"]) for row in fixture["files"] if row["byteSize"] <= 196608 or os.environ.get("SEMIO_BYTE_TREE_LARGE") == "1"]
rows = ",".join(f'({size}usize,{seed}usize,"{digest}")' for size, seed, digest in cases)
source = f'''mod tree {{
 pub const BYTE_CHUNK_BYTES:usize=65536; pub const BYTE_NODE_CHILDREN:usize=2048; pub const BYTE_FILE_MAXIMUM_BYTES:u64=1<<30;
 #[derive(Clone,Copy,Debug)] pub struct ByteReference{{pub root:[u8;32],pub byte_size:u64}}
 #[path="{owner}"] pub mod receipt;
}}
''' + r'''
use tree::receipt::{ByteTreeReceiptAction,ByteTreeReceiptWriter};
use semio_framework_job::{Generation,OperationId,OriginalJobFixtureCaller};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,ValueError};
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1000000,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128}}
fn run<T>(caller:&mut OriginalJobFixtureCaller, op:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<(T,RetainedCloneProgress),ValueError>)->T{
 caller.turn(grant(),|cx|{let grant=cx.retained_grant();let(answer,work)=cx.with_original_source_effect(grant,|_,effect|op(effect))?.expect("source effect");cx.consume_work(work);let(value,p)=answer?;cx.consume_retained(p)?;Ok(value)}).unwrap()
}
fn main(){
 let cases=CASES;
 for(size,seed,expected)in cases{
  let stock=RetainedCloneGrant{maximum_items:usize::MAX,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:128};
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(731),Generation(1),stock,semio_framework_job::default_now_us,u64::MAX,1<<32);caller.retain_dispatch().unwrap();
  let mut writer=run(&mut caller,|effect|ByteTreeReceiptWriter::admit(effect)).expect("writer admission");let(mut at,mut finishing,mut blobs)=(0,false,0);
  for _ in 0..size.saturating_mul(16).max(100000){
   if let Some((hash,bytes))=writer.pending(){assert_eq!(*semio_framework_hash::hash(bytes).as_bytes(),hash);run(&mut caller,|effect|writer.acknowledge(hash,effect).map(|p|((),p)));blobs+=1;continue}
   if let Some(reference)=writer.reference(){assert_eq!(reference.byte_size,size as u64);let root:String=reference.root.iter().map(|b|format!("{b:02x}")).collect();assert_eq!(root,expected);break}
   let mut input=[0u8;256];let n=(size-at).min(input.len());for(i,byte)in input[..n].iter_mut().enumerate(){let pos=at+i;*byte=((pos+seed+pos/65536*7)%251)as u8;}
   let action=writer.quote(n).action;
   if at==size&&!finishing&&matches!(action,ByteTreeReceiptAction::Append(0)){run(&mut caller,|effect|writer.finish(effect).map(|p|((),p)));finishing=true;continue}
   let used=run(&mut caller,|effect|writer.step(&input[..n],effect));at+=used;
  }
  assert!(writer.reference().is_some());assert!(blobs>0);drop(writer);caller.retire(grant());
 }
 {
 let stock=RetainedCloneGrant{maximum_items:usize::MAX,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:128};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(733),Generation(1),stock,semio_framework_job::default_now_us,u64::MAX,1<<32);caller.retain_dispatch().unwrap();
 let mut writer=run(&mut caller,|effect|ByteTreeReceiptWriter::admit(effect)).expect("writer admission");let(mut at,mut offered,mut finishing)=(0usize,false,false);
 for _ in 0..10000{
  if let Some((hash,_))=writer.pending(){run(&mut caller,|effect|writer.acknowledge(hash,effect).map(|p|((),p)));continue}
  if let Some(reference)=writer.reference(){let root:String=reference.root.iter().map(|b|format!("{b:02x}")).collect();assert_eq!(root,"SPECULATIVE_ROOT");assert_eq!(reference.byte_size,65536);break}
  if at==65536&&!offered{assert_eq!(run(&mut caller,|effect|writer.step(&[9],effect)),0);offered=true;continue}
  if offered&&!finishing&&matches!(writer.quote(0).action,ByteTreeReceiptAction::Append(0)){run(&mut caller,|effect|writer.finish(effect).map(|p|((),p)));finishing=true;continue}
  let mut input=[0u8;256];let n=(65536-at).min(256);for(i,byte)in input[..n].iter_mut().enumerate(){*byte=((at+i+5)%251)as u8;}
  at+=run(&mut caller,|effect|writer.step(&input[..n],effect));
 }
 assert!(writer.reference().is_some());drop(writer);caller.retire(grant());
 }
 let stock=RetainedCloneGrant{maximum_items:usize::MAX,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:128};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(732),Generation(1),stock,semio_framework_job::default_now_us,u64::MAX,1<<32);caller.retain_dispatch().unwrap();
 let mut writer=run(&mut caller,|effect|ByteTreeReceiptWriter::admit(effect)).expect("writer admission");
 assert_eq!(run(&mut caller,|effect|writer.step(&[120],effect)),1);
 run(&mut caller,|effect|writer.finish(effect).map(|p|((),p)));
 for _ in 0..100 {if writer.pending().is_some(){break}run(&mut caller,|effect|writer.step(&[],effect));}
 let(hash,_)=writer.pending().expect("pending receipt");let address:String=hash.iter().map(|b|format!("{b:02x}")).collect();assert_eq!(address,"RECEIPT_HASH");
 let wrong=caller.turn(grant(),|cx|{let(answer,work)=cx.with_original_source_effect(cx.retained_grant(),|_,effect|writer.acknowledge([0;32],effect))?.unwrap();cx.consume_work(work);cx.consume_retained(answer?)?;Ok(())});assert!(wrong.is_err());
 let blocked=caller.turn(grant(),|cx|{let(answer,work)=cx.with_original_source_effect(cx.retained_grant(),|_,effect|writer.cancel(effect))?.unwrap();cx.consume_work(work);cx.consume_retained(answer?)?;Ok(())});assert!(blocked.is_err());
 assert_eq!(writer.pending().unwrap().0,hash);run(&mut caller,|effect|writer.abandon(hash,effect).map(|p|((),p)));assert!(writer.terminal_is_empty());assert!(writer.reference().is_none());drop(writer);caller.retire(grant());
 println!("PASS actual Source-bound receipt writer against independent tree roots and receipt cancellation");
}
'''.replace("CASES", "[" + rows + "]").replace("RECEIPT_HASH", receipt["address"]).replace("SPECULATIVE_ROOT", receipt["speculativeNextByte"]["expectedRoot"])
binary = out / "byte-tree-receipts"
command = ["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", "-L", f"dependency={deps}", "--extern", f"semio_framework_value={value}", "--extern", f"semio_framework_value={value.with_suffix('.rmeta')}", "--extern", f"semio_framework_job={job}", "--extern", f"semio_framework_hash={hash_lib}", "-o", str(binary), "-"]
result = subprocess.run(command, input=source, text=True, timeout=120)
if result.returncode:
    sys.exit(result.returncode)
subprocess.run([str(binary)], check=True)
