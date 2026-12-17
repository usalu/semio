from pathlib import Path
import difflib
p=Path(__file__).parent;root=Path("🌎️hub/📇️directory/🪶️sqlite");base=root/"🦀️.rs";schema=root/"🗃️table-schema/🦀️.rs";port=Path("🌎️hub/📇️directory/🔌️port/🦀️.rs");directory=Path("🌎️hub/📇️directory/🦀️.rs");test=Path("🌎️hub/📇️directory/🪶️sqlite/🌱️creation-v1/🧪️tests/🔬️standalone/🦀️.rs");dispatch=Path("🌎️hub/📇️directory/🔀️dispatch/🦀️.rs");patch=""
def change(path,anchor,replace):
 global patch
 a=path.read_text();assert a.count(anchor)==1,(str(path),anchor);b=a.replace(anchor,replace);patch+="".join(difflib.unified_diff(a.splitlines(True),b.splitlines(True),fromfile="a/"+str(path),tofile="b/"+str(path)))
anchor='#[path = "🧺️artifact-cas/🦀️.rs"]\nmod artifact_cas;';change(base,anchor,anchor+'\n\n#[path = "🪪️checkpoint-page-membership/🦀️.rs"]\nmod checkpoint_page_membership;')
anchor="CREATE TABLE IF NOT EXISTS hub_artifact_cas_reservation (";change(schema,anchor,(p/"checkpoint-page-membership.sql").read_text()+anchor)
anchor="//#region 🔖️Dispatch";change(dispatch,anchor,'#[path = "🪪️checkpoint-page-membership/🦀️.rs"]\nmod checkpoint_page_membership;\n\n'+anchor)
anchor="pub use artifact_cas::ArtifactCasDirectory;";change(port,anchor,anchor+'\n\n#[path = "🪪️checkpoint-pages/🦀️.rs"]\nmod checkpoint_pages;\npub use checkpoint_pages::CheckpointPageDirectory;')
anchor="pub use port::{AdminOperationDirectory, AgentDelegationDirectory, ArtifactCasDirectory,";change(directory,anchor,anchor+" CheckpointPageDirectory,")
anchor="struct GenesisControl;";change(test,anchor,'#[path = "🪪️checkpoint-page-membership/🦀️.rs"]\nmod checkpoint_page_membership;\n\n'+anchor)
for src,target in [("checkpoint-page-membership.rs",root/"🪪️checkpoint-page-membership/🦀️.rs"),("checkpoint-page-membership-port.rs",port.parent/"🪪️checkpoint-pages/🦀️.rs"),("checkpoint-page-membership-dispatch.rs",dispatch.parent/"🪪️checkpoint-page-membership/🦀️.rs"),("checkpoint-page-service-test.rs",test.parent/"🪪️checkpoint-page-membership/🦀️.rs")]:patch+="".join(difflib.unified_diff([],(p/src).read_text().splitlines(True),fromfile="/dev/null",tofile="b/"+str(target)))
(p/"checkpoint-page-membership.DRAFT.patch").write_text(patch)
