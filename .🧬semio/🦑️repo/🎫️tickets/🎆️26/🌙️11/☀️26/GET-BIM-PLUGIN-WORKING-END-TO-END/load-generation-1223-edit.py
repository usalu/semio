import os,json
G='/private/tmp/claude-501/s/635607562008/scratchpad/generation'
B=G+'/b/'
M='🧰️framework/🛍️products/💻️os'
R=M+'/🔨️modules/📺️renderer/🧑‍🎨engine'
W=M+'/🔨️modules/🏪️store/👷️worker'
S=M+'/🔨️modules/🏪️store/🔄️sync'
E=R+'/🧱️elements/🏛️ShellHost'
def sub(path,old,new,count=1):
    p=B+path
    s=open(p,'rb').read().decode()
    crlf='\r\n' in s
    if crlf: old,new=old.replace('\n','\r\n'),new.replace('\n','\r\n')
    n=s.count(old)
    assert n==count,(path,old,n)
    open(p,'wb').write(s.replace(old,new).encode())
def new(path,text):
    p=B+path; os.makedirs(os.path.dirname(p),exist_ok=True); open(p,'wb').write(text.encode())

# ---- wire (TypeScript)
A='🧰️framework/🔨️modules/🛰️backbone/🎭️artifact-actor/🟦️.ts'
sub(A,'  | { readonly kind: "localDocumentArchive"; readonly archive: Uint8Array; readonly references?: string }\n',
'''  /** 💾️ The whole document. `generation` is the {@link ArtifactEvent} `documentArchiveReplaced` generation of the archive the writer holds (0 before any); the worker refuses another one as `stale-load`. */
  | { readonly kind: "localDocumentArchive"; readonly archive: Uint8Array; readonly generation: number; readonly references?: string }
''')
sub(A,'  | { readonly kind: "documentArchiveReplaced"; readonly archive: Uint8Array }\n',
'''  /** 🗃️ The stored document was replaced; `generation` counts these since the open and every write of it names it. */
  | { readonly kind: "documentArchiveReplaced"; readonly archive: Uint8Array; readonly generation: number }
''')
sub(A,'''    if (!["archive,kind", "archive,kind,references"].includes(Object.keys(message).sort().join(",")) || (''',
'''    if (!["archive,generation,kind", "archive,generation,kind,references"].includes(Object.keys(message).sort().join(",")) || !isLoadGeneration(message.generation) || (''')
sub(A,'return { kind: "localDocumentArchive", archive: message.archive, ...(','return { kind: "localDocumentArchive", archive: message.archive, generation: message.generation, ...(')
sub(A,'''    if (Object.keys(event).sort().join(",") !== "archive,kind" || !(event.archive instanceof Uint8Array) || event.archive.length === 0 || event.archive.length > DOCUMENT_ARCHIVE_MAXIMUM_BYTES) throw new Error("backbone worker response: invalid document archive");
    decodeDocumentArchiveBytes(event.archive);
    return event.kind === "documentArchiveHeld" ? { kind: "documentArchiveHeld", archive: event.archive } : { kind: "documentArchiveReplaced", archive: event.archive };
''','''    const replaced = event.kind === "documentArchiveReplaced";
    if (Object.keys(event).sort().join(",") !== (replaced ? "archive,generation,kind" : "archive,kind") || (replaced && !isLoadGeneration(event.generation)) || !(event.archive instanceof Uint8Array) || event.archive.length === 0 || event.archive.length > DOCUMENT_ARCHIVE_MAXIMUM_BYTES) throw new Error("backbone worker response: invalid document archive");
    decodeDocumentArchiveBytes(event.archive);
    return replaced ? { kind: "documentArchiveReplaced", archive: event.archive, generation: event.generation as number } : { kind: "documentArchiveHeld", archive: event.archive };
''')
sub(A,'export function wireArtifactActorMsg(','''const isLoadGeneration = (value: unknown): value is number => Number.isSafeInteger(value) && (value as number) >= 0;

export function wireArtifactActorMsg(''')

# ---- worker
D=W+'/🧾️document-state/🟦️.ts'
sub(D,'  folderBootstrapped: boolean;\n','''  folderBootstrapped: boolean;
  /** 🔢️ How often this open replaced the document ({@link adoptArchive}); a write naming another generation is refused. */
  loadGeneration: number;
''')
sub(D,'export function emitEvent(','''/** 🗃️ Announces a replacement of the document: every write posted before the program took it is stale from here on. */
export function adoptArchive(state: ArtifactState, archive: Uint8Array): void {
  state.loadGeneration += 1;
  emitEvent(state, { kind: "documentArchiveReplaced", archive, generation: state.loadGeneration });
}

export function emitEvent(''')
L=W+'/♻️artifact-lifecycle/🟦️.ts'
sub(L,'    folderBootstrapped: false,\n','    folderBootstrapped: false,\n    loadGeneration: 0,\n')
sub(L,'''const folder = folderBinding(state.config);
      if (folder) {
        noteArchiveImages''','''      if (message.generation !== state.loadGeneration) {
        takeFolderCoverage(state);
        setStatus(state, { writeFailure: { code: "stale-load" } });
        break;
      }
const folder = folderBinding(state.config);
      if (folder) {
        noteArchiveImages''')
F=W+'/📁️folder/🟦️.ts'
sub(F,'if (!echo) emitEvent(state, { kind: "documentArchiveReplaced", archive });','if (!echo) adoptArchive(state, archive);')
sub(F,'import { type ArtifactState, emitEvent } from','import { type ArtifactState, adoptArchive, emitEvent } from')
FW=W+'/📁️folder/✍️write/🟦️.ts'
sub(FW,'|| state.status.writeFailure.code === "hub-rejected")) {','|| state.status.writeFailure.code === "hub-rejected" || state.status.writeFailure.code === "stale-load")) {')
C=W+'/🗂️config-lane/🟦️.ts'
sub(C,'  emitEvent(state, { kind: "documentArchiveReplaced", archive });\n','  adoptArchive(state, archive);\n')
sub(C,'type ArtifactState, artifactScope, artifactState, documentServices, emitEvent, post','type ArtifactState, adoptArchive, artifactScope, artifactState, documentServices, post')
H=W+'/🚀️artifact-bootstrap/🟦️.ts'
sub(H,'emitEvent(state, { kind: "documentArchiveReplaced", archive });','adoptArchive(state, archive);')
sub(H,'type ArtifactState, artifactScope,','type ArtifactState, adoptArchive, artifactScope,')

# ---- shell
P=E+'/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts'
sub(P,'''  #owed = false;

  /** 💾️ `write`''','''  #owed = false;
  #generation = 0;
  #retried: number | null = null;

  /** 💾️ `write`''')
sub(P,'''  /** 🚫️ The program is about to take''','''  /** 🔢️ The load the program holds, which every write names: read it before the program's archive. */
  get generation(): number {
    return this.#generation;
  }

  /** 🚫️ The program is about to take''')
sub(P,'''  resume(): Promise<void> {
    this.#writable = true;''','''  resume(generation: number): Promise<void> {
    this.#generation = generation;
    this.#writable = true;''')
sub(P,'''  /** 📤️ The program published a batch. */''','''  /** 🔁️ A write was refused as `stale-load`: it is owed, and written at once only the first time the held load is refused. */
  refused(): Promise<void> {
    if (!this.#writable || this.#retried === this.#generation) {
      this.#owed = true;
      return Promise.resolve();
    }
    this.#retried = this.#generation;
    return this.#save();
  }

  /** 📤️ The program published a batch. */''')
sub(P,'export interface FolderReadBackPortsV1<Archive> {\n','export interface FolderReadBackPortsV1<Archive> {\n  readonly generation: number;\n')
sub(P,'''        await this.#persistence.resume();
        if (!current())''','''        await this.#persistence.resume(ports.generation);
        if (!current())''')
sub(P,'if (answered.taken) await this.#persistence.resume();','if (answered.taken) await this.#persistence.resume(ports.generation);')

V=E+'/🧵️backbone-worker/📬️document-event-messages/🟦️.ts'
sub(V,'owner.archive?.(message.event.archive);','owner.archive?.(message.event.archive, message.event.kind === "documentArchiveReplaced" ? message.event.generation : undefined);')
sub(V,'detach: refuse });','detach: refuse, generation: event.generation });')
sub(V,'''    entry.pendingMutations = event.pendingMutations;
    entry.unwritten?.status(event.pendingMutations);
''','''    entry.pendingMutations = event.pendingMutations;
    entry.unwritten?.status(event.pendingMutations);
    if (event.writeFailure?.code === "stale-load") void entry.persistence.refused().catch(error => failDocumentBackbone(runtimeKey, entry, error));
''')

O=E+'/🗄️shell-uri-documents/🔸️open-document/🟦️.ts'
sub(O,'''        const archive = await readOwnedDocumentArchiveV1(plugin, entry, runtimeKey, openDocumentSessionsRef.current).catch(''','''        const generation = persistence.generation;
        const archive = await readOwnedDocumentArchiveV1(plugin, entry, runtimeKey, openDocumentSessionsRef.current).catch(''')
sub(O,'kind: "localDocumentArchive", archive: archiveBytes }','kind: "localDocumentArchive", archive: archiveBytes, generation }')

X=E+'/📤️document-transfer-tabs/🔶️scope/🟦️.tsx'
sub(X,'''      const archive = await readOwnedDocumentArchiveV1(owned.handle, entry, runtimeKey, core.openDocumentSessionsRef.current);
      if (archive === null) throw new Error("natural-file.archive-owner-retired");''','''      const generation = entry.persistence.generation;
      const archive = await readOwnedDocumentArchiveV1(owned.handle, entry, runtimeKey, core.openDocumentSessionsRef.current);
      if (archive === null) throw new Error("natural-file.archive-owner-retired");''')
sub(X,'kind: "localDocumentArchive", archive: expected }','kind: "localDocumentArchive", archive: expected, generation }')

K=E+'/🛂️directory-route/🔶️catalog/🟦️.ts'
sub(K,'''    const submit = (): void => {
      if (submitted) return;''','''    const submit = (generation: number): void => {
      if (submitted) return;''')
sub(K,'kind: "localDocumentArchive", archive: admission.archive }','kind: "localDocumentArchive", archive: admission.archive, generation }')
sub(K,'        absent: submit,\n','        absent: () => submit(0),\n')
sub(K,'        archive: (archive) => {\n          if (sameLocalDocumentArchiveV1','        archive: (archive, generation) => {\n          if (sameLocalDocumentArchiveV1')
sub(K,'if (kept?.target === admission.document.target && kept.schema === schema) submit();','if (kept?.target === admission.document.target && kept.schema === schema) submit(generation ?? 0);')

SV=R+'/🧱️elements/🛠️ShellHelpers/💾️saved-state/🟦️.ts'
sub(SV,'"edit-not-stored", "document-too-large"] as const;','"edit-not-stored", "document-too-large", "stale-load"] as const;')
sub(SV,'''  "external-divergence": { en: "The folder changed outside this app.", de: "Der Ordner wurde außerhalb dieser App geändert." },
''','''  "external-divergence": { en: "The folder changed outside this app.", de: "Der Ordner wurde außerhalb dieser App geändert." },
  "stale-load": { en: "The stored document changed while it was being saved; nothing was overwritten.", de: "Das gespeicherte Dokument hat sich während des Speicherns geändert; nichts wurde überschrieben." },
''')
RV=R+'/🎯️targets/🧊️wgpu/📖️shell-vocab/🧵️task-manager-and-route-vocab/🦀️.rs'
sub(RV,'    ("saveFailure.external-divergence", "The folder changed outside this app.", "Der Ordner wurde außerhalb dieser App geändert."),\n',
'''    ("saveFailure.external-divergence", "The folder changed outside this app.", "Der Ordner wurde außerhalb dieser App geändert."),
    ("saveFailure.stale-load", "The stored document changed while it was being saved; nothing was overwritten.", "Das gespeicherte Dokument hat sich während des Speicherns geändert; nichts wurde überschrieben."),
''')
sub(RV,'("external-divergence", "saveFailure.external-divergence"), ','("external-divergence", "saveFailure.external-divergence"), ("stale-load", "saveFailure.stale-load"), ')

# ---- Rust
sub(S+'/📡️actor-message-bytes-status-and-events/🦀️.rs','''        ArtifactActorMsg::LocalDocumentArchive { archive, references } => {''','''        ArtifactActorMsg::LocalDocumentArchive { archive, references, generation: _ } => {
            add(&mut bytes, 8)?;''')
sub(S+'/📡️actor-message-bytes-status-and-events/🦀️.rs','''    /// 🗃️ The whole root plus recursive owned-member closure was replaced atomically.
    DocumentArchiveReplaced { archive: Vec<u8> },''','''    /// 🗃️ The whole root plus recursive owned-member closure was replaced atomically; `generation` counts these since the
    /// open and every [`ArtifactActorMsg::LocalDocumentArchive`] names it.
    DocumentArchiveReplaced { archive: Vec<u8>, generation: u64 },''')
sub(S+'/🗄️persistence-binding-actor-config-and-messages/🦀️.rs','''        #[value(default)]
        references: Vec<String>,
    },''','''        #[value(default)]
        references: Vec<String>,
        /// 🔢️ The [`ArtifactEvent::DocumentArchiveReplaced`] generation the writer holds, 0 before any; another one is refused as `stale-load`.
        generation: u64,
    },''')
N=S+'/🖥️native/🎭️actor'
sub(N+'/🔌️actor-socket-types-bootstrap-control-and-folder-endpoint/🦀️.rs','    pub(super) folder_overflow: bool,\n','''    pub(super) folder_overflow: bool,
    /// 🔢️ How often this open replaced the document ([`ArtifactActor::deliver_archive`]).
    pub(super) load_generation: u64,
    /// 🕰️ The newest whole-document write named another load and was refused.
    pub(super) stale_write: bool,
''')
sub(N+'/🎬️actor-construction-drive-and-commands/🦀️.rs','            folder_overflow: false,\n','            folder_overflow: false,\n            load_generation: 0,\n            stale_write: false,\n')
sub(N+'/🎬️actor-construction-drive-and-commands/🦀️.rs','''            ArtifactActorMsg::LocalDocumentArchive { archive, references } => {
                if self.remember_archive_images(&references).await {''','''            ArtifactActorMsg::LocalDocumentArchive { archive, references, generation } => {
                self.stale_write = generation != self.load_generation;
                if !self.stale_write && self.remember_archive_images(&references).await {''')
sub(N+'/🎬️actor-construction-drive-and-commands/🦀️.rs','''                        self.persist_archive(archive, decoded).await;
                    }
                }
                false''','''                        self.persist_archive(archive, decoded).await;
                    }
                }
                self.emit_status_if_changed().await;
                false''')
HF=N+'/📨️actor-hub-frames-acks-and-delivery/🦀️.rs'
sub(HF,'''        self.emit(ArtifactEvent::DocumentArchiveReplaced { archive: bytes });''','''        self.load_generation += 1;
        self.emit(ArtifactEvent::DocumentArchiveReplaced { archive: bytes, generation: self.load_generation });''')
sub(HF,'''        } else {
            None
        };
        let awaiting_hub''','''        } else if self.stale_write {
            Some(SyncWriteFailure::new("stale-load"))
        } else {
            None
        };
        let awaiting_hub''')
HL=N+'/🔗️actor-hub-link-and-bootstrap/🦀️.rs'
sub(HL,'self.emit(ArtifactEvent::DocumentArchiveReplaced { archive: archive_bytes });','self.deliver_archive(archive_bytes).await;')
sub(HL,'self.handle_cmd(ArtifactActorMsg::LocalDocumentArchive { archive, references: Vec::new() }).await;','self.handle_cmd(ArtifactActorMsg::LocalDocumentArchive { archive, references: Vec::new(), generation: self.load_generation }).await;')
NT=S+'/🖥️native/🧪️tests/🔬️unit/🦀️.rs'
sub(NT,'references: lines }).await;','references: lines, generation: 0 }).await;')
sub(NT,'references: vec![good, "zz".into()] }).await;','references: vec![good, "zz".into()], generation: 0 }).await;')
RT=S+'/🧪️tests/🔬️unit/💾️folder-storage-round-trips/🦀️.rs'
s=open(B+RT,'rb').read().decode()
import re
s2,n=re.subn(r'(ArtifactActorMsg::LocalDocumentArchive \{ archive[^{}]*?references: [^{}]*?)( \}\))',r'\1, generation: 0\2',s)
print('round-trips',n); open(B+RT,'wb').write(s2.encode())
WD=S+'/🌐️wasm/🎭️actor'
sub(WD+'/🎛️wasm-actor-state-status-and-connect/🦀️.rs','    pub remote: ChannelBackboneRemote,\n    pub events: broadcast::Sender<ArtifactEvent>,\n','''    pub remote: ChannelBackboneRemote,\n    pub events: broadcast::Sender<ArtifactEvent>,
    /// 🔢️ How often this open replaced the document.
    pub load_generation: u64,
''')
sub(WD+'/📡️wasm-actor-protocol-and-spawn/🦀️.rs','        events,\n        hub_base_url,','        events,\n        load_generation: 0,\n        hub_base_url,')
sub(WD+'/🚇️wasm-actor-relay-and-bootstrap/🦀️.rs','let _ = self.events.send(ArtifactEvent::DocumentArchiveReplaced { archive });','''self.load_generation += 1;
        let _ = self.events.send(ArtifactEvent::DocumentArchiveReplaced { archive, generation: self.load_generation });''')
sub(M+'/🔨️modules/🌉️mcp/🏠️workspace/🛂️gateway-backend/🌐️hub-session-documents/🦀️.rs','ArtifactEvent::DocumentArchiveReplaced { archive } =>','ArtifactEvent::DocumentArchiveReplaced { archive, .. } =>')
sub(R+'/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🎬️shell-actions/🦀️.rs','ArtifactEvent::DocumentArchiveReplaced { archive } => {','ArtifactEvent::DocumentArchiveReplaced { archive, .. } => {')

sub(E+'/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts','readonly archive?: (archive: Uint8Array) => void }>','readonly archive?: (archive: Uint8Array, generation?: number) => void }>')

# ---- existing tests
sub(W+'/🧪️tests/🔒️atomic-edit-durability/🟦️.ts','members: [] }) });','members: [] }), generation: 0 });')
sub(W+'/🧪️tests/💀️killed-process-durability/📥️child/🟦️.ts','parent_spr: [], members: [] }) });','parent_spr: [], members: [] }), generation: 0 });')
sub(M+'/🧪️tests/🎚️config-facet-fold/🟦️.ts','kind: "localDocumentArchive", archive: archive }','kind: "localDocumentArchive", archive: archive, generation: 0 }')
T1=M+'/🧪️tests/🧾️app-channel-codec/🔸️tags-appframe-variant-per/🟦️.ts'
s=open(B+T1,'rb').read().decode()
s2,n=re.subn(r'(kind: "(?:localDocumentArchive|documentArchiveReplaced)", archive(?:: Uint8Array\.of\(2\))?)( \})',r'\1, generation: 0\2',s); print('codec',n); open(B+T1,'wb').write(s2.encode())
FA=M+'/🧪️tests/🧪️folder-archive-restore/🟦️.ts'
s=open(B+FA,'rb').read().decode()
s2,n=re.subn(r'(kind: "localDocumentArchive", archive(?:: (?:second|first|encodeDocumentArchiveBytes\([^()]*\.archive\(\)\)))?)( \} \})',r'\1, generation: 0\2',s); print('restore',n)
a='message: { kind: "localDocumentArchive", archive: bytesOf(step.write) }'; assert s2.count(a)==1
s2=s2.replace(a,'message: { kind: "localDocumentArchive", archive: bytesOf(step.write), generation: events(posted, "documentArchiveReplaced").length }')
open(B+FA,'wb').write(s2.encode())
FWA=M+'/🧪️tests/💾️folder-write-acknowledgment/🟦️.ts'
sub(FWA,'        worker.testSeams.workerPostTestSink = () => {};\n','''        let generation = 0;
        worker.testSeams.workerPostTestSink = (message) => {
          if (message.kind === "event" && message.event.kind === "documentArchiveReplaced") generation = message.event.generation;
        };
''')
sub(FWA,'send({ kind: "localDocumentArchive", archive: archiveBytes(step.archive) });','send({ kind: "localDocumentArchive", archive: archiveBytes(step.archive), generation });')
DO=R+'/🧪️tests/📬️document-observer/🟦️.ts'
s=open(B+DO,'rb').read().decode()
for a,b_ in [('event: { kind: "documentArchiveReplaced", archive: bytes }','event: { kind: "documentArchiveReplaced", archive: bytes, generation: 1 }'),('archive: new Uint8Array([1, 2]) }','archive: new Uint8Array([1, 2]), generation: 1 }'),('expect(observed).toHaveBeenCalledWith(bytes);','expect(observed).toHaveBeenCalledWith(bytes, 1);')]:
    assert s.count(a)>=1,(a); s=s.replace(a,b_)
open(B+DO,'wb').write(s.encode())
CR=R+'/🧪️tests/🗃️catalog-recorder/🟦️.tsx'
s=open(B+CR,'rb').read().decode()
s2,n=re.subn(r'(kind: "documentArchiveReplaced", archive: archive\((?:catalog|\{ documents: \[[^\]]*\] \})\))( \})',r'\1, generation: 1\2',s); print('recorder',n); open(B+CR,'wb').write(s2.encode())
NS=R+'/🧪️tests/💾️natural-scope/🟦️.tsx'
sub(NS,'persistence: { writable: true }','persistence: { writable: true, generation: 0 }',3)
sub(E+'/🗂️local-documents/🧪️tests/🧷️shell-wiring/🟦️.tsx','persistence: { writable: true }','persistence: { writable: true, generation: 0 }')

# ---- schema, fixture, laws
new(S+'/🧬️schema/load-generation/🔣️.json', json.dumps({
 "$schema":"https://json-schema.org/draft/2020-12/schema","$id":"https://semio.tech/schema/store/sync/load-generation.json",
 "title":"Load generation",
 "description":"A whole-document write names the replacement of the document its writer holds; the receiver refuses any other as stale-load and leaves the stored bytes. Mirrors: TypeScript ArtifactActorMsg/ArtifactEvent (🛰️backbone/🎭️artifact-actor), Rust ArtifactActorMsg/ArtifactEvent (🏪️store/🔄️sync). `archive` is bytes on the wire.",
 "$defs":{
  "generation":{"type":"integer","minimum":0,"maximum":9007199254740991},
  "documentArchiveReplaced":{"type":"object","additionalProperties":False,"required":["kind","archive","generation"],"properties":{"kind":{"const":"documentArchiveReplaced"},"archive":True,"generation":{"$ref":"#/$defs/generation","minimum":1}}},
  "localDocumentArchive":{"type":"object","additionalProperties":False,"required":["kind","archive","generation"],"properties":{"kind":{"const":"localDocumentArchive"},"archive":True,"generation":{"$ref":"#/$defs/generation"},"references":{"type":"string"}}},
  "refusal":{"type":"object","additionalProperties":False,"required":["code"],"properties":{"code":{"const":"stale-load"}}}
 }},ensure_ascii=False,indent=2)+'\n')
def w(name,gen,refused=False): return {"write":name,"generation":gen,"refused":refused}
new(M+'/🔨️modules/🏪️store/🧪️tests/🧫️fixtures/🧫️load-generation/🔣️.json', json.dumps({
 "note":"One open folder document. `write`: a whole-document write naming the load generation its writer holds. `adopt`: another writer replaces the stored document and the receiver reads it, which is the next generation. After every step the folder holds `stored`; a refused write reports stale-load. The names stand for distinct documents.",
 "cases":[
  {"id":"a-write-of-the-held-load-is-written","steps":[{**w("a",0),"stored":"a"},{**w("a2",0),"stored":"a2"}]},
  {"id":"a-write-posted-before-the-adopted-archive-was-loaded-is-refused","steps":[{**w("a",0),"stored":"a"},{"adopt":"b","stored":"b"},{**w("a2",0,True),"stored":"b"}]},
  {"id":"the-write-of-the-new-load-is-written-after-a-refusal","steps":[{**w("a",0),"stored":"a"},{"adopt":"b","stored":"b"},{**w("a2",0,True),"stored":"b"},{**w("b2",1),"stored":"b2"}]},
  {"id":"a-write-of-a-load-two-replacements-old-is-refused","steps":[{**w("a",0),"stored":"a"},{"adopt":"b","stored":"b"},{"adopt":"c","stored":"c"},{**w("b2",1,True),"stored":"c"},{**w("c2",2),"stored":"c2"}]},
  {"id":"a-generation-the-receiver-never-announced-is-refused","steps":[{**w("a",0),"stored":"a"},{**w("a2",1,True),"stored":"a"}]}
 ]},ensure_ascii=False,indent=2)+'\n')
new(M+'/🧪️tests/🧪️load-generation/🟦️.ts','''/** 🔢️ LAW: a whole-document write names the load its writer holds; after the worker replaced the document, a write posted earlier is refused as `stale-load`, said in words, and the stored bytes stay. A refused program writes again once it has loaded. Corpus `../../🔨️modules/🏪️store/🧪️tests/🧫️fixtures/🧫️load-generation/🔣️.json`; messages validate against `🔄️sync/🧬️schema/load-generation` with Ajv. */
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import corpus from "../../🔨️modules/🏪️store/🧪️tests/🧫️fixtures/🧫️load-generation/🔣️.json";
import schema from "../../🔨️modules/🏪️store/🔄️sync/🧬️schema/load-generation/🔣️.json";
import { encodeDocumentArchiveBytes } from "../../🟦️.ts";
import type { ArtifactState } from "../../🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";
import { artifacts, setWorkerPostTestSink } from "../../🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";
import { handleLocalMsg, newArtifactState } from "../../🔨️modules/🏪️store/👷️worker/♻️artifact-lifecycle/🟦️.ts";
import { pollFolderOnce } from "../../🔨️modules/🏪️store/👷️worker/📁️folder/🟦️.ts";
import { FolderArchivePersistenceV1 } from "../../🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";
import { saveFailureTextV1 } from "../../🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/💾️saved-state/🟦️.ts";

type Step = Readonly<{ write?: string; adopt?: string; generation?: number; refused?: boolean; stored: string }>;
const folder = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/load-generation" } as const;
const bytes = (name: string) => encodeDocumentArchiveBytes({ parent_pack: new TextEncoder().encode(name), parent_spr: [], members: [] });
const valid = (definition: string, value: unknown) => new Ajv2020({ strict: false }).compile({ ...schema, $ref: `#/$defs/${definition}` })(value);

for (const [index, testCase] of corpus.cases.entries())
  test(testCase.id, async () => {
    let stored: Uint8Array | null = null;
    const replaced: unknown[] = [];
    const original = globalThis.fetch;
    globalThis.fetch = (async (_url: string, init?: RequestInit) => {
      if (init?.method === "PUT") stored = new Uint8Array(init.body as ArrayBuffer).slice();
      return stored === null || init?.method === "PUT" ? new Response(null, { status: init?.method === "PUT" ? 200 : 204 }) : new Response(stored.slice(), { status: 200 });
    }) as unknown as typeof fetch;
    setWorkerPostTestSink((message) => {
      if (message.kind === "event" && message.event.kind === "documentArchiveReplaced") replaced.push(message.event);
    });
    const state: ArtifactState = newArtifactState({ documentId: "document", schema: "test.document", actor: "actor", bindings: [folder], watchExternal: false } as never, `load-generation-${index}`, new BroadcastChannel(`load-generation-${index}`), "client");
    artifacts.set(state.runtimeKey, state);
    try {
      await pollFolderOnce(state, folder);
      for (const step of testCase.steps as readonly Step[]) {
        if (step.adopt !== undefined) {
          stored = bytes(step.adopt);
          await pollFolderOnce(state, folder);
          expect(valid("documentArchiveReplaced", replaced.at(-1))).toBe(true);
        } else {
          const message = { kind: "localDocumentArchive", archive: bytes(step.write!), generation: step.generation! } as const;
          expect(valid("localDocumentArchive", message)).toBe(true);
          await handleLocalMsg(state, message);
          expect(state.status.writeFailure?.code).toBe(step.refused ? "stale-load" : undefined);
          if (step.refused) {
            expect(valid("refusal", state.status.writeFailure)).toBe(true);
            expect(saveFailureTextV1(state.status.writeFailure!, "en")).not.toBe(saveFailureTextV1(state.status.writeFailure!, "de"));
          }
        }
        expect([...stored!]).toEqual([...bytes(step.stored)]);
      }
    } finally {
      artifacts.delete(state.runtimeKey);
      state.channel.close();
      globalThis.fetch = original;
    }
  });

test("a refused program writes again once it holds the new load, and only once per load while it does not", async () => {
  const written: number[] = [];
  const persistence: FolderArchivePersistenceV1 = new FolderArchivePersistenceV1(async () => void written.push(persistence.generation));
  persistence.suspend();
  await persistence.refused();
  expect(written).toEqual([]);
  await persistence.resume(1);
  expect(written).toEqual([1]);
  await persistence.refused();
  await persistence.refused();
  expect(written).toEqual([1, 1]);
});
''')
# Rust law
sub(NT,'''    #[semio_framework_async_macros::async_test]
    async fn an_archive_of_thousands_of_images''','''    async fn named_archive(name: &str) -> Vec<u8> {
        let spr = semio_os_store_text_io::text_format::empty_document_spr(DOCUMENT, SCHEMA).await;
        let payload = semio_os_spr::OpPayload { text: None, binary: Some(vec![1]) };
        let edit = semio_os_spr::HistoryEdit { line: None, id: name.into(), actor: Some("local".into()), started_at: "0".into(), finished_at: None, verb: None, ops: vec![payload.clone()], inverse: vec![payload], meta: None, lane: None };
        let spr = semio_os_store_text_io::text_format::append_history_events_to_spr(&spr, &[edit], &[]).await.unwrap();
        semio_os_spr::encode_document_archive_bytes(&semio_os_spr::DocumentArchivePack { parent_pack: name.as_bytes().to_vec(), parent_spr: spr, members: Vec::new() }).unwrap()
    }

    /// 🔢️ Corpus `🏪️store/🧪️tests/🧫️fixtures/🧫️load-generation`, the same one the browser worker runs.
    #[semio_framework_async_macros::async_test]
    async fn a_write_of_a_replaced_load_leaves_the_folder_bytes_identical() {
        let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧫️load-generation/🔣️.json")).unwrap();
        for case in corpus["cases"].as_array().unwrap() {
            let id = case["id"].as_str().unwrap();
            let directory = Folder::new("generation");
            let storage = semio_os_store_sync_native::FolderEventLogStorage::new(directory.0.clone());
            let (mut actor, mut observed) = actor(&directory).await;
            let mut failure = None;
            for step in case["steps"].as_array().unwrap() {
                if let Some(name) = step["adopt"].as_str() {
                    storage.write_archive(DOCUMENT, SCHEMA, &named_archive(name).await).await.unwrap();
                    actor.handle_test_cmd(ArtifactActorMsg::ExternalChanged).await;
                } else {
                    let archive = named_archive(step["write"].as_str().unwrap()).await;
                    actor.handle_test_cmd(ArtifactActorMsg::LocalDocumentArchive { archive, references: Vec::new(), generation: step["generation"].as_u64().unwrap() }).await;
                }
                while let Ok(event) = observed.try_recv() {
                    if let ArtifactEvent::Status(status) = event {
                        failure = status.write_failure.map(|failure| failure.code);
                    }
                }
                if step["write"].is_string() {
                    assert_eq!(failure.as_deref(), step["refused"].as_bool().unwrap().then_some("stale-load"), "{id}");
                }
                assert_eq!(storage.read_archive(DOCUMENT).await.unwrap(), Some(named_archive(step["stored"].as_str().unwrap()).await), "{id}");
            }
        }
    }

    #[semio_framework_async_macros::async_test]
    async fn an_archive_of_thousands_of_images''')
# folder-read-back ports
RB=M+'/🧪️tests/🧪️folder-read-back/🟦️.ts'
s=open(B+RB,'rb').read().decode()
s2,n=re.subn(r'(?<![\w.])cancelled,(?=\s)','cancelled, generation: 1,',s); print('read-back ports',n); open(B+RB,'wb').write(s2.encode())
