from pathlib import Path
import hashlib,json
root=Path.cwd()
ticket=Path(__file__).parent
law=json.loads((ticket/"🧫️replay-census-relocation.json").read_text())
base=root/"🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store"
old=base/"⚙️engine/📥️lifted/🏪️store/replay-census.rs"
new=base/"🔗️read/🔬️replay-census/🦀️.rs"
assert not old.exists(),"old owner still compiles census"
s=new.read_text()
s=s.replace("use crate::ArtifactDerivedReplay;","use super::*;",1).replace("pub fn before<P,M>(owner:&ArtifactDerivedReplay<P,M>,identity:NativeAllocationIdentity)","pub(super) fn before<P,M>(owner:&ArtifactDerivedReplay<P,M>,control:&semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)",1).replace("pub fn after<P,M>","pub(super) fn after<P,M>",1).replace("owner.generation,identity)","owner.generation,control.ledger_identity())",1)
assert len(s.encode())==law["originalBytes"]
assert hashlib.sha256(s.encode()).hexdigest()==law["originalSha256"],"receipt body or contract changed"
engine=(base/"⚙️engine/📥️lifted/🏪️store/🦀️.rs").read_text()
assert "pub use semio_os_store_read::replay_census;" in engine
assert "replay_census::before(owner,control.ledger_identity())" in engine
assert "replay_census::after(census,owner)" in engine
assert 'replay-census = ["semio-os-store-read/replay-census"]' in (base/"⚙️engine/📦️packages/🦀️rust/Cargo.toml").read_text()
assert "pub mod replay_census;" in (base/"🔗️read/🦀️.rs").read_text()
print("replay census relocation: original 5320-byte receipt implementation preserved, identity and feature forwarding matched")
