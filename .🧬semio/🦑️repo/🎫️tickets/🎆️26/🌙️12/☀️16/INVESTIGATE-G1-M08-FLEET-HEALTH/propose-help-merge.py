from pathlib import Path
import difflib,hashlib
ticket=Path(__file__).parent
path=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/📖️help/🗃️data/📦️packages/🦀️rust/build.rs")
local=path.read_text()
incoming_hash="70b02a50852f49e50bb51dcaf18c1913104bedfa282bf8c69eb720d9ba36f161"
local_hash="57ec5a99c35c34cd7edd7c84b24ff73b4ece2c58eef5cc36c6fc3b3d9d73c5af"
incoming=(Path("/Volumes/semio-store/v1/blobs")/incoming_hash[:2]/incoming_hash).read_text()
assert hashlib.sha256(local.encode()).hexdigest()==local_hash
assert hashlib.sha256(incoming.encode()).hexdigest()==incoming_hash
def normalized(text):
 lines=[line for line in text.splitlines() if not line.startswith("//!") and line.strip()!="use std::{env, path::PathBuf};"]
 return "".join(lines).replace("std::path::PathBuf","PathBuf").replace("std::env::var_os","env::var_os").replace(" ","")
assert normalized(local)==normalized(incoming)
old="//! 🏗️ Compiles exact help data and lookup ranges from the owned catalogues."
new="//! 🏗️ Compiles authored repository help catalogues into exact data and lookup ranges."
assert incoming.count(old)==1
merged=incoming.replace(old,new,1)
generated=ticket/"🗑️generated";generated.mkdir(exist_ok=True)
patch="".join(difflib.unified_diff(local.splitlines(True),merged.splitlines(True),fromfile=str(path),tofile=str(path)))
(generated/"help-build-merge.patch").write_text(patch)
(ticket/"help-build-reconciliation.md").write_text("# Help Build Conflict Proposal\n\nThe current local and incoming versions have the same normalized executable body after accounting for the import aliases. The proposal keeps the incoming Rust code and combines both docstring meanings. The recorded base is absent; the server matched the incoming hash at 21:33 only. The patch is unapplied; refresh both sides and validate before resolving.\n")
print("candidate prepared; executable bodies equivalent after import normalization")
