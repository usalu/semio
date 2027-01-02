import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const ticket = import.meta.dirname;
const generated = join(ticket, "🗑️generated");
const dir = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🫧️transient";
const rootFile = dir + "/🦀️.rs";
const epochFile = dir + "/pane-epoch.rs";
const nativePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const before = "1d0b4ab12bf6fc9698574348e196a9785b9e147c0004c06ee9c2831eeaff36b8";
const sha = (bytes: string | Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const receipt = await readFile(join(generated,"bim-candidate-source-1625.json"));
assert.equal(sha(receipt),nativePin);
const { root } = JSON.parse(receipt.toString());
const retained = await readFile(join(root,rootFile));
assert.equal(sha(retained),before);
await assert.rejects(readFile(join(root,epochFile)),{code:"ENOENT"});
let source = retained.toString();

/** 🧰️ Applies a change only to its single retained source anchor. */
function change(anchor: string, replacement: string) {
  assert.equal(source.split(anchor).length,2,anchor);
  source = source.replace(anchor,replacement);
}

change('use std::any::Any;','#[path="pane-epoch.rs"]\nmod pane_epoch;\nuse pane_epoch::PaneEpoch;\nuse std::any::Any;\nuse std::num::NonZeroU64;');
change('pub struct WindowTransientAuthority {\n', 'pub struct WindowTransientAuthority {\n    pane_epoch: Option<NonZeroU64>,\n');
change('pub(crate) document_generation: u64,\n    publication:', 'pub(crate) document_generation: u64,\n    pane_epoch: Option<NonZeroU64>,\n    publication:');
change('struct WindowTransientPartition<O: WindowTransientOwner> {\n', 'struct WindowTransientPartition<O: WindowTransientOwner> {\n    pane_epoch: PaneEpoch,\n');
change('Self { store: store::TransientStore::new(O::State::default()),',
  'Self { pane_epoch: PaneEpoch::default(), store: store::TransientStore::new(O::State::default()),');
change('pub trait ErasedWindowTransientStoreOwner: Send {', `pub trait ErasedWindowTransientStoreOwner: Send {
    fn mount_pane(&mut self, window_id: &str, epoch: NonZeroU64) -> bool;
    fn retire_pane(&mut self, window_id: &str, epoch: NonZeroU64) -> bool;
    fn admits_pane(&self, window_id: &str, epoch: Option<NonZeroU64>) -> bool;`);
change('impl<O: WindowTransientOwner> ErasedWindowTransientStoreOwner for TypedWindowTransientStoreOwner<O> {', `impl<O: WindowTransientOwner> ErasedWindowTransientStoreOwner for TypedWindowTransientStoreOwner<O> {
    fn mount_pane(&mut self, window_id: &str, epoch: NonZeroU64) -> bool {
        self.partitions.get_mut(window_id).is_some_and(|partition| partition.pane_epoch.mount(epoch))
    }

    fn retire_pane(&mut self, window_id: &str, epoch: NonZeroU64) -> bool {
        self.partitions.get_mut(window_id).is_some_and(|partition| partition.pane_epoch.retire(epoch))
    }

    fn admits_pane(&self, window_id: &str, epoch: Option<NonZeroU64>) -> bool {
        self.partitions.get(window_id).is_some_and(|partition| partition.pane_epoch.admits(epoch))
    }
`);
change('WindowTransientAuthority{window_id:String::new()', 'WindowTransientAuthority{pane_epoch:partition.pane_epoch.captured(),window_id:String::new()');
change('Ok(WindowTransientAuthority {\n            window_id', 'Ok(WindowTransientAuthority {\n            pane_epoch: partition.pane_epoch.captured(),\n            window_id');
const beginArgs = 'expected_generation: u64, document_generation: u64, mutation: WindowTransientMutation';
assert.equal(source.split(beginArgs).length,3);
source = source.replaceAll(beginArgs,'expected_generation: u64, document_generation: u64, pane_epoch: Option<NonZeroU64>, mutation: WindowTransientMutation');
change('TypedWindowTransientPublication::<O> { window_id, document_generation, publication,',
  'TypedWindowTransientPublication::<O> { window_id, document_generation, pane_epoch, publication,');
change('        let store=&mut self.partition(&publication.window_id).store;', `        if !self.admits_pane(&publication.window_id, publication.pane_epoch) {
            publication.begin_close();
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("window-transient.mount-epoch"), "window publication belongs to a retired pane").into());
        }
        let store=&mut self.partition(&publication.window_id).store;`);
change('        self.partition(&publication.window_id).store.withdraw_overtaken(&mut publication.publication)', `        if !self.admits_pane(&publication.window_id, publication.pane_epoch) {
            if publication.accepted_receipt().is_some() || matches!(publication.phase(), store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase::Closing | store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase::Complete) {
                return false;
            }
            publication.begin_close();
            return true;
        }
        self.partition(&publication.window_id).store.withdraw_overtaken(&mut publication.publication)`);
change('        let document_generation = self.document_generation;\n        match self.owners.get_mut(authority.window_kind_id.as_str()).and_then(Option::as_mut) {\n            Some(owner) => owner.begin(operation, authority.generation, document_generation, mutation),', `        let document_generation = self.document_generation;
        match self.owners.get_mut(authority.window_kind_id.as_str()).and_then(Option::as_mut) {
            Some(owner) if owner.admits_pane(&authority.window_id, authority.pane_epoch) =>
                owner.begin(operation, authority.generation, document_generation, authority.pane_epoch, mutation),
            Some(_) => refuse(mutation, "window-transient.mount-epoch", "window emission belongs to a retired pane"),`);
change('        authority.snapshot.document_generation != self.document_generation\n    }', `        authority.snapshot.document_generation != self.document_generation ||
            self.owners.get(authority.window_kind_id.as_str()).and_then(Option::as_ref)
                .is_some_and(|owner| !owner.admits_pane(&authority.window_id, authority.pane_epoch))
    }`);
const doc = '    /// 📬️ Begins publishing `mutation` under the operation\'s captured `authority`; a refusal hands the mutation back.';
change(doc, `    /// 🌱️ Binds an existing pane partition to the epoch authenticated by its host lifecycle.
    pub fn mount_pane(&mut self, kind: &str, id: &str, epoch: NonZeroU64) -> bool {
        self.owners.get_mut(kind).and_then(Option::as_mut).is_some_and(|owner| owner.mount_pane(id, epoch))
    }

    /// 🛑️ Revokes new and in-flight publication work for the exact retired pane.
    pub fn retire_pane(&mut self, kind: &str, id: &str, epoch: NonZeroU64) -> bool {
        self.owners.get_mut(kind).and_then(Option::as_mut).is_some_and(|owner| owner.retire_pane(id, epoch))
    }

${doc}`);

const output = join(generated,"bim-pane-publication-epoch-stage");
await mkdir(output,{recursive:true});
const changes = [];
for (const [path,preimage,value] of [[rootFile,before,source],[epochFile,null,await readFile(join(ticket,"bim-pane-publication-epoch.rs"),"utf8")]] as const) {
  const after = sha(value);
  await writeFile(join(output,after),value);
  changes.push({path,before:preimage,after,source:"object",stage:"host"});
}
const result = JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes,nativePin},null,2) + "\n";
await writeFile(join(output,"review.json"),result);
console.log(JSON.stringify({reviewSha256:sha(result),paths:changes.length}));
