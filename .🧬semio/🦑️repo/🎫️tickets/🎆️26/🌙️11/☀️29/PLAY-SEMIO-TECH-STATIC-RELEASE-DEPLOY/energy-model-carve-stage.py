#!/usr/bin/env python3
import json, shutil, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
STAGE = Path(__file__).resolve().parent / "🗑️generated" / "e"
SUBSETS = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/"
MODEL = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/"
INIT = SUBSETS + "🌱️initialization/"
REL_INIT = INIT[len(MODEL):]
ROOT_RS = INIT + "🦀️.rs"
ROOT_TOML = INIT + "📦️packages/🦀️rust/Cargo.toml"
WORKSPACE_TOML = MODEL + "Cargo.toml"
OWNERS = "📋️build-owners.json"
TEST_RS = INIT + "🧪️tests/🛂️authorities.rs"
CHECKOUT = [ROOT_RS, ROOT_TOML, WORKSPACE_TOML, OWNERS]
PREFIX = "semio-s-artifact-energy-model-initialization-"
CRATES = {
    "snap": ("📸️snap", "snapshot-authority", "🛰️", "Energy shared snapshot retirement authority"),
    "init": ("🥚️init", "initial-authority", "🥚", "Energy owned snapshot retirement authority"),
    "mut": ("🧬️mut", "mutation-authority", "🪬", "Energy mutation retirement authority"),
    "wire": ("🧵️wire", "operation-wire-authority", "🪢", "Energy operation wire authority"),
    "own": ("🏛️own", "owners-authority", "🏛", "Energy document store owners authority"),
    "disp": ("🧹️disp", "cursor-authority", "🧯", "Energy store cursor disposer authority"),
}
ORDER = ("disp", "init", "mut", "wire", "own", "snap")


def crate_dir(key):
    return INIT + CRATES[key][0] + "/"


def package(key):
    return PREFIX + CRATES[key][1]


def emoji(key):
    return CRATES[key][2].replace(chr(0xfe0f), "") + chr(0xfe0f)


def sub(text, old, new):
    assert text.count(old) == 1, (text.count(old), old[:90])
    return text.replace(old, new)


OWNED = '''impl ArtifactOwnedValueRetirementFactory<@T@> for @N@ {
 fn retirement_birth_bytes(&self,value:&@T@)->usize{<Bounded as ArtifactOwnedValueRetirementFactory<@T@>>::retirement_birth_bytes(&Bounded::new(),value)}
 fn retire_owned_work_demand(&self,value:&@T@)->Result<u64,ValueError>{<Bounded as ArtifactOwnedValueRetirementFactory<@T@>>::retire_owned_work_demand(&Bounded::new(),value)}
 fn retire_owned_demands(&self,value:&@T@)->Result<RetirementDemand,ValueError>{<Bounded as ArtifactOwnedValueRetirementFactory<@T@>>::retire_owned_demands(&Bounded::new(),value)}
 fn retirement_cold_bytes(&self,value:&@T@)->Option<usize>{<Bounded as ArtifactOwnedValueRetirementFactory<@T@>>::retirement_cold_bytes(&Bounded::new(),value)}
 fn retirement_cold_release(&self,value:@T@)->Result<usize,@T@>{<Bounded as ArtifactOwnedValueRetirementFactory<@T@>>::retirement_cold_release(&Bounded::new(),value)}
 fn retire_owned<'reply>(&self,value:&mut Option<@T@>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'reply>)->Complete<'reply>{<Bounded as ArtifactOwnedValueRetirementFactory<@T@>>::retire_owned(&Bounded::new(),value,effect,reply)}
 fn recover_retire_owned<'reply>(&self,value:&mut Option<@T@>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'reply>)->Complete<'reply>{<Bounded as ArtifactOwnedValueRetirementFactory<@T@>>::recover_retire_owned(&Bounded::new(),value,effect,reply)}
}
'''

SHARED = '''impl SnapshotRetirementFactory<@T@> for @N@ {
 fn retirement_birth_bytes(&self,snapshot:&Storage)->usize{<Bounded as SnapshotRetirementFactory<@T@>>::retirement_birth_bytes(&Bounded::new(),snapshot)}
 fn retire_demands(&self,snapshot:&Storage)->Result<RetirementDemand,ValueError>{<Bounded as SnapshotRetirementFactory<@T@>>::retire_demands(&Bounded::new(),snapshot)}
 fn retire_work_demand(&self,snapshot:&Storage)->Result<u64,ValueError>{<Bounded as SnapshotRetirementFactory<@T@>>::retire_work_demand(&Bounded::new(),snapshot)}
 fn retire<'reply>(&self,snapshot:&mut Option<Storage>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'reply>)->Complete<'reply>{<Bounded as SnapshotRetirementFactory<@T@>>::retire(&Bounded::new(),snapshot,effect,reply)}
 fn recover_retire<'reply>(&self,snapshot:&mut Option<Storage>,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'reply>)->Complete<'reply>{<Bounded as SnapshotRetirementFactory<@T@>>::recover_retire(&Bounded::new(),snapshot,effect,reply)}
}
'''

HEAD = '''use semio_framework_value::{@TRAIT@,ErasedSnapshotRetirement,FactoryProducerReply,FactoryProducerReplyComplete,OriginalRetirementFailure,RetainedAllocationEffect,RetirementDemand,ValueError};
use semio_os_kernel::os_store::document_store_owners::BoundedArtifactRetirementFactory;
'''

ALIASES = '''type Reply<'reply>=FactoryProducerReply<'reply,dyn ErasedSnapshotRetirement,OriginalRetirementFailure>;
type Complete<'reply>=FactoryProducerReplyComplete<'reply,OriginalRetirementFailure>;
'''


def head_use(trait):
    return HEAD.replace("@TRAIT@", trait)


def retirement_struct(doc, name, key):
    return f'''/// {emoji(key)} {doc}
#[derive(Clone,Copy,Default,semio_framework_value::FactoryPayloadRetirement)]
pub struct {name};
impl {name}{{pub const fn new()->Self{{Self}}}}
'''


def snap_source():
    head = f"//! {emoji('snap')} Energy shared snapshot retirement authority: the single compilation unit that instantiates the bounded shared-snapshot retirement of `EnergyModelSnapshot`.\n"
    use = head_use("SnapshotRetirementFactory") + "use semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage;\nuse semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot;\n"
    types = "type Bounded=BoundedArtifactRetirementFactory<EnergyModelSnapshot>;\ntype Storage=SharedOriginalStorage<EnergyModelSnapshot>;\n" + ALIASES
    doc = "Bounded shared-snapshot retirement of one Energy snapshot, delegating to the framework factory so quotes and receipts stay identical."
    body = retirement_struct(doc, "EnergySnapshotRetirement", "snap")
    impls = SHARED.replace("@T@", "EnergyModelSnapshot").replace("@N@", "EnergySnapshotRetirement")
    return head + use + types + body + impls


def init_source():
    head = f"//! {emoji('init')} Energy owned snapshot retirement authority: the single compilation unit that instantiates the bounded owned-value retirement of `EnergyModelSnapshot`.\n"
    use = head_use("ArtifactOwnedValueRetirementFactory") + "use semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot;\n"
    types = "type Bounded=BoundedArtifactRetirementFactory<EnergyModelSnapshot>;\n" + ALIASES
    doc = "Bounded owned-value retirement of one Energy snapshot, delegating to the framework factory so quotes and receipts stay identical."
    body = retirement_struct(doc, "EnergyInitialRetirement", "init")
    impls = OWNED.replace("@T@", "EnergyModelSnapshot").replace("@N@", "EnergyInitialRetirement")
    return head + use + types + body + impls


def mut_source():
    head = f"//! {emoji('mut')} Energy mutation retirement authority: the single compilation unit that instantiates the bounded retirement of `EnergyModelMutation`.\n"
    use = head_use("ArtifactOwnedValueRetirementFactory") + "use semio_s_artifact_energy_model_mutations::EnergyModelMutation;\n"
    types = "type Bounded=BoundedArtifactRetirementFactory<EnergyModelMutation>;\n" + ALIASES
    doc = "Bounded owned-value retirement of one Energy mutation, delegating to the framework factory so quotes and receipts stay identical."
    body = retirement_struct(doc, "EnergyMutationRetirement", "mut")
    impls = OWNED.replace("@T@", "EnergyModelMutation").replace("@N@", "EnergyMutationRetirement")
    return head + use + types + body + impls


def wire_source():
    head = f"//! {emoji('wire')} Energy operation wire authority: the single compilation unit that instantiates the original operation wire of `EnergyModelMutation`.\n"
    use = "use semio_os_kernel::ArtifactOperationWire;\nuse semio_s_artifact_energy_model_mutations::EnergyModelMutation;\n"
    wire = f'''/// {emoji('wire')} The Energy catalog's operation wire: canonical tree, original receiving and target, original edit message and batch digest.
pub fn operation_wire()->ArtifactOperationWire<EnergyModelMutation>{{
 semio_os_store_operation_wire::original_edit::with_original_edit_message(ArtifactOperationWire::<EnergyModelMutation>::canonical().with_original_receiving().with_original_target(|operation|Some(operation))).with_batch_digest()
}}
'''
    return head + use + wire


def own_source():
    head = f"//! {emoji('own')} Energy document store owners authority: the single compilation unit that instantiates `DocumentStoreOwners` for the Energy snapshot and mutation pair.\n"
    use = '''use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetirementDemand,ValueError,retained_clone::RetainedCloneBirthDemand};
use semio_os_kernel::os_store::document_store_owners::{DocumentStoreOwners,DocumentStoreOwnersAdmissionError};
use semio_s_artifact_energy_model_initialization_cursor_authority::EnergyCursorDisposer;
use semio_s_artifact_energy_model_initialization_initial_authority::EnergyInitialRetirement;
use semio_s_artifact_energy_model_initialization_mutation_authority::EnergyMutationRetirement;
use semio_s_artifact_energy_model_initialization_operation_wire_authority::operation_wire;
use semio_s_artifact_energy_model_initialization_snapshot_authority::EnergySnapshotRetirement;
use semio_s_artifact_energy_model_mutations::{EnergyModelMutation,EnergyModelMutationPreparationFactory};
use semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot;
use std::mem::size_of;
'''
    body = f'''/// {emoji('own')} The Energy document store owners.
pub type Owners=DocumentStoreOwners<EnergyModelSnapshot,EnergyModelMutation>;
/// {emoji('own')} The outcome of admitting the Energy document store owners.
pub type Admission=Result<(Owners,RetainedCloneProgress),DocumentStoreOwnersAdmissionError<EnergyModelSnapshot,EnergyModelMutation>>;
fn source_copy()->usize{{2*size_of::<EnergyCursorDisposer>()+2*size_of::<Owners>()}}
fn birth()->RetainedCloneBirthDemand{{RetainedCloneBirthDemand{{capacity_bytes:0,depth:0}}}}
/// {emoji('own')} The quote for admitting the Energy owners with one shared semantic preparation.
pub fn energy_source_demands()->Result<RetirementDemand,ValueError>{{
 Owners::shared_semantic_source_demands::<EnergySnapshotRetirement,EnergyInitialRetirement,EnergyMutationRetirement,EnergyCursorDisposer,EnergyModelMutationPreparationFactory>(birth(),source_copy())
}}
/// {emoji('own')} Admits the Energy owners with the authority newtypes, the shared preparation factory and the Energy operation wire.
pub fn admit_energy_sources(grant:RetainedCloneGrant)->Admission{{
 Owners::admit_source_constructor_with_shared_semantic_preparation(grant,birth(),source_copy(),||(EnergySnapshotRetirement::new(),EnergyInitialRetirement::new(),EnergyMutationRetirement::new(),EnergyCursorDisposer::new(),EnergyModelMutationPreparationFactory::default())).map(|(mut owners,progress)|{{owners.operation_wire=operation_wire();(owners,progress)}})
}}
'''
    return head + use + body


def disp_source():
    head = f"//! {emoji('disp')} Energy store cursor disposer authority: the single compilation unit that instantiates the owned-store cursor close for the Energy snapshot and mutation pair.\n"
    use = '''use semio_framework_value::retained_clone::RetainedCloneStep;
use semio_framework_value::{OriginalRetirementPoll,RetainedAllocationEffect,RetirementDemand,ValueError};
use semio_os_kernel::os_store::{ArtifactStoreCloseHost,ArtifactStoreCloseView,ArtifactStoreCursorDisposer,ArtifactStoreOwnedDisposer};
use semio_s_artifact_energy_model_mutations::EnergyModelMutation;
use semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot;
type Inner=ArtifactStoreCursorDisposer<EnergyModelSnapshot,EnergyModelMutation>;
'''
    d = "<Inner as ArtifactStoreOwnedDisposer<EnergyModelSnapshot,EnergyModelMutation>>"
    body = f'''/// {emoji('disp')} The framework cursor disposer of the Energy pair behind one concrete, layout-identical owner.
#[derive(Default)]
pub struct EnergyCursorDisposer(Inner);
impl EnergyCursorDisposer{{pub fn new()->Self{{Self(Inner::new())}}}}
impl ArtifactStoreOwnedDisposer<EnergyModelSnapshot,EnergyModelMutation> for EnergyCursorDisposer {{
 fn close_step(&mut self,store:&mut ArtifactStoreCloseView<'_,EnergyModelSnapshot,EnergyModelMutation>,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{{{d}::close_step(&mut self.0,store,effect)}}
 fn terminal_is_empty(&self,store:&dyn ArtifactStoreCloseHost<EnergyModelSnapshot,EnergyModelMutation>)->bool{{{d}::terminal_is_empty(&self.0,store)}}
 fn demands(&self,store:&dyn ArtifactStoreCloseHost<EnergyModelSnapshot,EnergyModelMutation>,maximum_body_bytes:usize)->Result<RetirementDemand,ValueError>{{{d}::demands(&self.0,store,maximum_body_bytes)}}
 fn close_uninstalled_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{{{d}::close_uninstalled_step(&mut self.0,effect)}}
 fn uninstalled_demands(&self,maximum_body_bytes:usize)->Result<RetirementDemand,ValueError>{{{d}::uninstalled_demands(&self.0,maximum_body_bytes)}}
 fn uninstalled_terminal_is_empty(&self)->bool{{{d}::uninstalled_terminal_is_empty(&self.0)}}
 fn close_phase_witness(&self)->String{{{d}::close_phase_witness(&self.0)}}
}}
'''
    return head + use + body


def manifest(key, deps, workspace_up="../../../../../../../.."):
    lines = "\n".join(f"{name} = {spec}" for name, spec in deps)
    return f'''[package]
workspace = "{workspace_up}"
name = "{package(key)}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "{CRATES[key][3]}"

[package.metadata.semio]
role = "library"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
{lines}
'''


WS = "{ workspace = true }"


def manifests(opwire_path):
    return {
        "init": manifest("init", [("semio-framework-value", WS), ("semio-os-kernel", WS), ("semio-s-artifact-energy-model-snapshot", WS)]),
        "snap": manifest("snap", [("semio-framework-value", WS), ("semio-os-kernel", WS), ("semio-s-artifact-energy-model-snapshot", WS)]),
        "mut": manifest("mut", [("semio-framework-value", WS), ("semio-os-kernel", WS), ("semio-s-artifact-energy-model-mutations", WS)]),
        "wire": manifest("wire", [("semio-os-kernel", WS), ("semio-os-store-operation-wire", opwire_path), ("semio-s-artifact-energy-model-mutations", WS)]),
        "disp": manifest("disp", [("semio-framework-value", WS), ("semio-os-kernel", WS), ("semio-s-artifact-energy-model-mutations", WS), ("semio-s-artifact-energy-model-snapshot", WS)]),
        "own": manifest("own", [(package(k), WS) for k in ("disp", "init", "mut", "snap", "wire")] + [("semio-framework-value", WS), ("semio-os-kernel", WS), ("semio-s-artifact-energy-model-mutations", WS), ("semio-s-artifact-energy-model-snapshot", WS)]),
    }


TEST = f'''//! 🛂️ The authority carve changes where Energy retirement is compiled, never what it quotes or owns.
use super::*;
use semio_framework_value::retained_clone::RetainedCloneBirthDemand;
use semio_s_artifact_energy_model_initialization_cursor_authority::EnergyCursorDisposer;
use semio_s_artifact_energy_model_initialization_initial_authority::EnergyInitialRetirement;
use semio_s_artifact_energy_model_initialization_mutation_authority::EnergyMutationRetirement;
use semio_s_artifact_energy_model_initialization_snapshot_authority::EnergySnapshotRetirement;
use store::os_store::document_store_owners::{{BoundedArtifactRetirementFactory as Bounded,DocumentStoreOwnerProducer}};
use store::os_store::ArtifactStoreCursorDisposer;
type Plain=ArtifactStoreCursorDisposer<EnergyModelSnapshot,EnergyModelMutation>;
#[test]fn authority_wrappers_quote_exactly_the_framework_bounded_factories(){{
 let children=RetainedCloneBirthDemand{{capacity_bytes:0,depth:0}};
 let copy=2*size_of::<Plain>()+2*size_of::<Owners>();
 let plain=Owners::shared_semantic_source_demands::<Bounded<EnergyModelSnapshot>,Bounded<EnergyModelSnapshot>,Bounded<EnergyModelMutation>,Plain,EnergyModelStorePreparationFactory>(children,copy).unwrap();
 let wrapped=EnergyModelCatalog::source_demands().unwrap();
 assert_eq!((wrapped.copy_bytes,wrapped.capacity_bytes,wrapped.release_bytes,wrapped.depth),(plain.copy_bytes,plain.capacity_bytes,plain.release_bytes,plain.depth));
 assert_eq!(Owners::source_birth_bytes::<EnergySnapshotRetirement,EnergyInitialRetirement,EnergyMutationRetirement,EnergyCursorDisposer>().unwrap(),Owners::source_birth_bytes::<Bounded<EnergyModelSnapshot>,Bounded<EnergyModelSnapshot>,Bounded<EnergyModelMutation>,Plain>().unwrap());
}}
#[test]fn authority_wrappers_keep_the_framework_layouts(){{
 assert_eq!(size_of::<EnergyCursorDisposer>(),size_of::<Plain>());
 assert_eq!(size_of::<EnergySnapshotRetirement>(),size_of::<Bounded<EnergyModelSnapshot>>());
 assert_eq!(size_of::<EnergyInitialRetirement>(),size_of::<Bounded<EnergyModelSnapshot>>());
 assert_eq!(size_of::<EnergyMutationRetirement>(),size_of::<Bounded<EnergyModelMutation>>());
}}
'''


def owners_entries(text):
    anchor = '"name": "semio-s-artifact-energy-model-initialization",'
    start = text.index(anchor)
    assert text.count(anchor) == 1
    block_start = text.rindex("    {\n", 0, start)
    block_end = text.index("    },\n", start) + len("    },\n")
    block = text[block_start:block_end]
    new = ""
    for key in ORDER:
        name = package(key)
        root = INIT + CRATES[key][0] + "/📦️packages/🦀️rust"
        entry = block.replace("semio-s-artifact-energy-model-initialization", name).replace(INIT + "📦️packages/🦀️rust", root)
        assert entry.count(root) == 2 and name in entry
        new += entry
    return text[:block_end] + new + text[block_end:]


def workspace_edits(text):
    member = f'    "{REL_INIT}📦️packages/🦀️rust",\n'
    assert text.count(member) == 1
    added = "".join(f'    "{REL_INIT}{CRATES[k][0]}/📦️packages/🦀️rust",\n' for k in ORDER)
    text = text.replace(member, member + added)
    if not text.endswith("\n"):
        text += "\n"
    for k in ORDER:
        text += f'\n[workspace.dependencies.{package(k)}]\npath = "{REL_INIT}{CRATES[k][0]}/📦️packages/🦀️rust"\n'
    return text


def root_toml_edits(text):
    op = [line for line in text.splitlines() if line.startswith("semio-os-store-operation-wire = ")]
    assert len(op) == 1
    opwire = op[0].split(" = ", 1)[1].replace('path = "', 'path = "../', 1)
    text = text.replace(op[0] + "\n", "")
    marker = "semio-s-artifact-energy-model-mutations = "
    line = [l for l in text.splitlines() if l.startswith(marker)]
    assert len(line) == 1
    text = text.replace(line[0] + "\n", line[0] + "\n" + f"{package('own')} = {WS}\n")
    dev = "serde_json.workspace = true\n"
    assert text.count(dev) == 1
    text = text.replace(dev, dev + "".join(f"{package(k)} = {WS}\n" for k in ("disp", "init", "mut", "snap")))
    return text, opwire


def root_rs_edits(text):
    text = sub(text, "use semio_framework_value::{RetirementDemand,RetainedCloneGrant,RetainedCloneProgress,ValueError,retained_clone::RetainedCloneBirthDemand};\n", "use semio_framework_value::{RetirementDemand,RetainedCloneGrant,RetainedCloneProgress,ValueError};\n")
    text = sub(text, "use semio_s_artifact_energy_model_mutations::EnergyModelMutation;\nuse std::mem::size_of;\n", "use semio_s_artifact_energy_model_mutations::EnergyModelMutation;\nuse semio_s_artifact_energy_model_initialization_owners_authority::{Owners,admit_energy_sources,energy_source_demands};\n#[cfg(test)]use std::mem::size_of;\n")
    text = sub(text, "type Owners=store::os_store::document_store_owners::DocumentStoreOwners<EnergyModelSnapshot,EnergyModelMutation>;\n", "")
    text = sub(text, "type SnapshotRetirement=store::os_store::document_store_owners::BoundedArtifactRetirementFactory<EnergyModelSnapshot>;\n", "")
    text = sub(text, "type MutationRetirement=store::os_store::document_store_owners::BoundedArtifactRetirementFactory<EnergyModelMutation>;\n", "")
    text = sub(text, "type Disposer=store::os_store::ArtifactStoreCursorDisposer<EnergyModelSnapshot,EnergyModelMutation>;\n", "")
    text = sub(text, "fn source_copy()->usize{2*size_of::<Disposer>()+2*size_of::<Owners>()}\n", "")
    lines = text.split("\n")
    demands = [i for i, l in enumerate(lines) if l.startswith(" fn source_demands()")]
    admits = [i for i, l in enumerate(lines) if l.startswith(" fn admit_sources(")]
    assert len(demands) == 1 and len(admits) == 1
    lines[demands[0]] = " fn source_demands()->Result<RetirementDemand,ValueError>{energy_source_demands()}"
    lines[admits[0]] = " fn admit_sources(grant:RetainedCloneGrant)->Result<(Owners,RetainedCloneProgress),store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<EnergyModelSnapshot,EnergyModelMutation>>{admit_energy_sources(grant)}"
    text = "\n".join(lines)
    tail = '#[cfg(test)]#[path="🧪️tests/🏪️store.rs"]mod tests;'
    return sub(text, tail, tail + '\n#[cfg(test)]#[path="🧪️tests/🛂️authorities.rs"]mod authority_tests;')


def build(read):
    out = {}
    out[ROOT_RS] = root_rs_edits(read(ROOT_RS))
    toml, opwire = root_toml_edits(read(ROOT_TOML))
    out[ROOT_TOML] = toml
    out[WORKSPACE_TOML] = workspace_edits(read(WORKSPACE_TOML))
    out[OWNERS] = owners_entries(read(OWNERS))
    out[TEST_RS] = TEST
    srcs = {"snap": snap_source(), "mut": mut_source(), "wire": wire_source(), "own": own_source(), "init": init_source(), "disp": disp_source()}
    mans = manifests(opwire)
    for k in CRATES:
        out[crate_dir(k) + "🦀️.rs"] = srcs[k]
        out[crate_dir(k) + "📦️packages/🦀️rust/Cargo.toml"] = mans[k]
    return out


def verify(out):
    json.loads(out[OWNERS])
    for rel in out:
        longest = len(str(STAGE / "tree" / rel))
        assert longest < 256, (longest, rel)
    for k in CRATES:
        assert out[crate_dir(k) + "🦀️.rs"].count("{") == out[crate_dir(k) + "🦀️.rs"].count("}")
    for k in CRATES:
        manifest_dir = ROOT / crate_dir(k) / "📦️packages/🦀️rust"
        text = out[crate_dir(k) + "📦️packages/🦀️rust/Cargo.toml"]
        assert (manifest_dir / ("../" * 8) / "Cargo.toml").resolve() == (ROOT / WORKSPACE_TOML).resolve()
        for line in text.splitlines():
            if "path = " in line and "workspace" not in line:
                target = line.split('path = "', 1)[1].split('"', 1)[0]
                assert (ROOT / crate_dir(k) / "📦️packages/🦀️rust" / target / "Cargo.toml").parent.resolve().joinpath("Cargo.toml").exists() or (ROOT / MODEL / "Cargo.toml").exists()
    emojis = [emoji(k) for k in CRATES]
    assert len(set(emojis)) == len(CRATES)
    for e in emojis + [chr(0x1f6c2) + chr(0xfe0f)]:
        for path in (ROOT / INIT).rglob("*"):
            if path.is_file() and path.suffix in (".rs", ".toml", ".json"):
                assert e not in path.read_text(encoding="utf-8"), (e, path)


def main():
    dry = "--dry" in sys.argv
    if dry:
        out = build(lambda rel: (ROOT / rel).read_text(encoding="utf-8"))
        verify(out)
        print(f"dry run ok: {len(out)} files")
        return
    if STAGE.exists():
        shutil.rmtree(STAGE)
    subprocess.run(["repo", "land", "checkout", str(STAGE), *CHECKOUT], cwd=ROOT, check=True)
    out = build(lambda rel: (STAGE / "tree" / rel).read_text(encoding="utf-8"))
    verify(out)
    for rel, text in out.items():
        target = STAGE / "tree" / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
