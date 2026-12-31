"""🧪 Run the real inline carrier tests with the pinned value and JSON crates."""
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
serde = library("serde_json", "serde_json")
carrier = (root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📦️carrier/🦀️.rs").resolve()
inline = (root / "✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/📥️inline-carrier/🦀️.rs").resolve()
preparation = (root / "✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🧰️carrier-preparation/🦀️.rs").resolve()
source = f'#[path = "{carrier}"] mod schema_carrier; mod carrier {{ pub use crate::schema_carrier::*; pub use crate::schema_carrier::Refusal as SourceCarrierRefusal; }} use carrier::{{Frame, Unit}}; const INLINE_SOURCE_MAX_DECODED_BYTES:usize=4096; #[path = "{inline}"] mod inline_carrier; pub use inline_carrier::{{CapturedClaim, ClaimCapture, InlineCarrierRefusal, INLINE_CARRIER_MAX_BYTES, parse_inline_header}}; pub use carrier::SOURCE_CARRIER_HEADER_BYTES; #[path = "{preparation}"] mod preparation;' + r'''
use preparation::SourceCarrierPreparation; use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
fn main() {
 let grant=RetainedCloneGrant{maximum_items:128,maximum_copy_bytes:8192,maximum_capacity_bytes:8192,maximum_release_bytes:8192,maximum_depth:64};
 let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant}; let mut wallet=AuthoringWallet::new(grant,1<<20);
 for malformed in 0..3 {
  let mut bytes=carrier::encode_source_carrier("x",Unit::Millimetre,Frame::ZUp,&vec![0;4097]).unwrap(); if malformed==1 {bytes[0]=0;} if malformed==2 {bytes.pop();}
  let mut input=Some(bytes); let(t,_)=wallet.run_settled(grant,1,|effect|{let result=SourceCarrierPreparation::start(&mut input,8,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();
  let(owner,progress)=t.result.unwrap();wallet.post(progress).unwrap();let mut owner=owner.unwrap();
  let(t,_)=wallet.run_settled(denied,1,|effect|{let result=owner.step(8,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert_eq!(t.work,0);assert!(t.result.is_ok());assert_eq!(owner.pack_limit(),None);
  let(t,_)=wallet.run_settled(grant,1,|effect|{let result=owner.step(8,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();
  if malformed==0 {assert_eq!(t.work,1);wallet.post(t.result.unwrap()).unwrap();assert_eq!(owner.pack_limit(),Some(InlineCarrierRefusal::PackLimit{bytes:4097,maximum:4096}));assert!(!owner.ready());owner.cancel();assert_eq!(owner.pack_limit(),None);}else {assert!(t.result.is_err());assert_eq!(owner.pack_limit(),None);}
 } println!("PASS paid carrier cause, cancellation, and malformed precedence");
}
'''
binary = out / "inline-pack-limit-wallet"
print(f"Pinned value crate: {value}", flush=True)
command = ["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", "-L", f"dependency={deps}", "--extern", f"semio_framework_value={value}", "--extern", f"semio_framework_value={value.with_suffix('.rmeta')}", "--extern", f"serde_json={serde}", "-o", str(binary), "-"]
result = subprocess.run(command, input=source, text=True, timeout=120)
if result.returncode:
    sys.exit(result.returncode)
subprocess.run([str(binary)], check=True)
