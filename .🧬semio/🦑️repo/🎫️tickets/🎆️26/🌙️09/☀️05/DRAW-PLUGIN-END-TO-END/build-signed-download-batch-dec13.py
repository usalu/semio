"""📦 Stage signed typed-download batch transport against the pinned archive."""
from pathlib import Path
from zipfile import ZipFile
import difflib,hashlib,json
T=Path(__file__).resolve().parent
archive=T/"🗑️generated/wgpu-typed-download-confirmed-close-dec13.zip"
assert hashlib.sha256(archive.read_bytes()).hexdigest()=="32c7566a20c62df040e7ccc6ea3ed41a38b03bd77ee8100b1555fabde1f1747c"
with ZipFile(archive) as z:
 def find(suffix):
  names=[n for n in z.namelist() if n.startswith("tree/") and n.endswith(suffix)]
  assert len(names)==1,(suffix,names)
  return names[0][5:]
 action=find("🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts")
 worker=find("🧷️actor-reservation/🎯️action-dispatch/🟦️.ts")
 schema=find("🎯️action-handoff/🧬️schema/🔣️.json")
 test=find("🎯️action-dispatch/🧪️tests/🟦️.test.ts")
 custody=find("🗃️state/📦️typed-download.ts")
 old={p:z.read("tree/"+p).decode() for p in (action,worker,schema,test,custody)}
 def rep(s,a,b):
  assert s.count(a)==1,(a,s.count(a))
  return s.replace(a,b)
 a=old[action]
 a=rep(a,"import { admitSegmentedDownloadOperationId, SEGMENTED_DOWNLOAD_CONTRACT }", "import { admitSegmentedDownloadOperationId, admitTypedDownloadBatch, SEGMENTED_DOWNLOAD_CONTRACT }")
 a=rep(a,'Readonly<{ tag: "chunk"; bytes: readonly number[] } |', 'Readonly<{ tag: "chunks"; pages: readonly Uint8Array[] } |')
 a=rep(a,'  const result = object(x.result, "typed-download.result", ["tag"], ["bytes"]);\n  if (x.action === "read" && result.tag === "chunk") return { origin: typedDownloadOrigin(x.origin), action: x.action, result: { tag: "chunk", bytes: bytes(result.bytes, "typed-download.bytes", SEGMENTED_DOWNLOAD_CONTRACT.chunkBytes) } };\n  if (Object.hasOwn(result, "bytes")','  const result = object(x.result, "typed-download.result", ["tag"], ["pages"]);\n  if (x.action === "read" && result.tag === "chunks") return { origin: typedDownloadOrigin(x.origin), action: x.action, result: { tag: "chunks", pages: admitTypedDownloadBatch(result.pages) } };\n  if (Object.hasOwn(result, "pages")')
 w=old[worker]
 w=rep(w,'import { createShardCommandIngressPages }','import { admitTypedDownloadBatch, createShardCommandIngressPages }')
 w=rep(w,'            if (outcome.tag === "chunk") {\n              if (!(outcome.val instanceof Uint8Array) || outcome.val.length === 0 || outcome.val.length > 4096) throw new Error("typed-download.chunk-invalid");\n              result = { tag: "chunk", bytes: Array.from(outcome.val) };','            if (outcome.tag === "chunks") {\n              result = { tag: "chunks", pages: admitTypedDownloadBatch(outcome.val) };')
 s=old[schema]
 before='''            "tag",
            "bytes"
          ],
          "properties": {
            "tag": {
              "const": "chunk"
            },
            "bytes": {
              "type": "array",
              "minItems": 1,
              "maxItems": 4096,
              "items": {
                "type": "integer",
                "minimum": 0,
                "maximum": 255
              }
            }'''
 after='''            "tag",
            "pages"
          ],
          "properties": {
            "tag": {
              "const": "chunks"
            },
            "pages": {
              "type": "array",
              "minItems": 1,
              "maxItems": 16,
              "items": {
                "type": "array",
                "minItems": 1,
                "maxItems": 4096,
                "items": {
                  "type": "integer",
                  "minimum": 0,
                  "maximum": 255
                }
              }
            }'''
 s=rep(s,before,after);json.loads(s)
 t=old[test]
 t=rep(t,'{tag:"chunk",val:Uint8Array.from([1,2])}', '{tag:"chunks",val:[Uint8Array.from([1,2]),Uint8Array.from([3])]}')
 t=rep(t,'{tag:"chunk",bytes:[1,2]}', '{tag:"chunks",pages:[Uint8Array.from([1,2]),Uint8Array.from([3])]}')
 t=rep(t, '    expect(parseBrowserActorActionResultV1(reply).typedDownload).toEqual({origin,action,result:action==="read"?{tag:"chunks",pages:[Uint8Array.from([1,2]),Uint8Array.from([3])]}:{tag:"pending"}});', '''    expect(parseBrowserActorActionResultV1(reply).typedDownload).toEqual({origin,action,result:action==="read"?{tag:"chunks",pages:[Uint8Array.from([1,2]),Uint8Array.from([3])]}:{tag:"pending"}});
    if (action === "read") {
      const wire = encodeBackboneWorkerResponse({ ...reply, clientInstanceId: fixture.clientInstanceId });
      const restored = decodeBackboneWorkerResponse(wire);
      expect(restored.kind).toBe("browser-actor-action-result");
      if (restored.kind !== "browser-actor-action-result") throw Error("wrong result");
      const result = restored.typedDownload!.result;
      expect(result).toEqual({tag:"chunks",pages:[Uint8Array.from([1,2]),Uint8Array.from([3])]});
      const valid = new Ajv({ strict:true }).addSchema(schema).getSchema(schema.$id + "#/definitions/typedDownloadResult")!;
      expect(valid({tag:"chunks",pages:[[1,2],[3]]})).toBe(true);
      for (const pages of [[], [new Uint8Array()], Array.from({length:17},()=>new Uint8Array([1])), [new Uint8Array(4097)], [[1,2]]]) {
        expect(() => parseBrowserActorActionResultV1({...reply,typedDownload:{origin,action,result:{tag:"chunks",pages}}})).toThrow();
      }
    }''')
 c=old[custody]
 c=rep(c, '  private readonly observed = new Set<string>();', '  private readonly observed = new Set<string>();\n  private readonly terminal = new Map<string, { row: SignedDownloadCapture<Child, Lifetime>; action: "read" | "retire"; result: "complete" | "accepted" | "unknown"; published: boolean }>();')
 c=rep(c, '    const key = signedDownloadKey(token), prior = this.rows.get(key);', '    const key = signedDownloadKey(token), prior = this.rows.get(key) ?? this.terminal.get(key)?.row;')
 c=rep(c, '  find(token: SignedDownloadToken): SignedDownloadCapture<Child, Lifetime> | undefined { return this.rows.get(signedDownloadKey(token)); }', '  find(token: SignedDownloadToken): SignedDownloadCapture<Child, Lifetime> | undefined { const key=signedDownloadKey(token); return this.rows.get(key) ?? this.terminal.get(key)?.row; }')
 c=rep(c, '  transferred(row: SignedDownloadCapture<Child, Lifetime>): boolean {\n    const key=signedDownloadKey(row.token);\n    if (this.rows.get(key)!==row) return false;\n    this.observed.delete(key);\n    return this.rows.delete(key);\n  }', '''  terminalResult(row: SignedDownloadCapture<Child, Lifetime>) { const entry=this.terminal.get(signedDownloadKey(row.token)); return entry?.row===row ? entry : undefined; }
  markTerminal(row: SignedDownloadCapture<Child, Lifetime>, action: "read" | "retire", result: "complete" | "accepted" | "unknown"): boolean {
    const key=signedDownloadKey(row.token);
    if (this.rows.get(key)!==row || this.terminal.has(key)) return false;
    this.terminal.set(key,{row,action,result,published:false});
    return true;
  }
  transferred(row: SignedDownloadCapture<Child, Lifetime>): boolean {
    const key=signedDownloadKey(row.token), entry=this.terminal.get(key);
    if (this.rows.get(key)!==row || !entry || entry.row!==row) return false;
    this.observed.delete(key); this.rows.delete(key); entry.published=true;
    while ([...this.terminal.values()].filter(item => item.published).length > this.capacity) {
      const oldest=[...this.terminal].find(([, item]) => item.published);
      if (!oldest) break;
      this.terminal.delete(oldest[0]);
    }
    return true;
  }''')
 c=rep(c, '    this.rows.clear(); this.observed.clear(); return true;', '    this.rows.clear(); this.observed.clear();\n    for (const [key, entry] of this.terminal) if (entry.row.child===child && entry.row.lifetime===lifetime) this.terminal.delete(key);\n    return true;')
 w=rep(w, '          const value = await this.hub.lanes.invokeTypedDownload(child, payload.action === "read" ? "readTypedDownload" : "retireTypedDownload", origin as never, () => this.hub.backbone.assertDocumentOwnerCurrent());', '''          const retainedTerminal = this.session.typedDownloads.terminalResult(captured);
          const value = retainedTerminal
            ? { outcome: retainedTerminal.action === "read" ? {tag:retainedTerminal.result} : retainedTerminal.result, refusal:null }
            : await this.hub.lanes.invokeTypedDownload(child, payload.action === "read" ? "readTypedDownload" : "retireTypedDownload", origin as never, () => this.hub.backbone.assertDocumentOwnerCurrent());''')
 w=rep(w, '          let result: unknown;\n          if (payload.action === "read") {', '          let result: unknown;\n          if (retainedTerminal && retainedTerminal.action !== payload.action) result = {tag:"unknown"};\n          else if (payload.action === "read") {')
 w=rep(w, '          if (!this.session.typedDownloads.observe(captured)) throw new Error("signed-download-custody-changed");\n          const transferred = payload.action === "retire" ? (receipt.outcome === "accepted" || receipt.outcome === "unknown") : (receipt.outcome as { tag: string }).tag === "complete";\n          if (transferred) {', '''          if (!retainedTerminal && !this.session.typedDownloads.observe(captured)) throw new Error("signed-download-custody-changed");
          const transferred = retainedTerminal !== undefined || (payload.action === "retire" ? (receipt.outcome === "accepted" || receipt.outcome === "unknown") : (receipt.outcome as { tag: string }).tag === "complete");
          if (transferred && !retainedTerminal && !this.session.typedDownloads.markTerminal(captured, payload.action, payload.action === "read" ? "complete" : receipt.outcome as "accepted" | "unknown")) throw new Error("signed-download-custody-changed");
          if (transferred && !retainedTerminal?.published) {''')
 w=rep(w, '            await this.hub.patches.driveTurnResult(initial, child, assertCaptured);\n          }', '            await this.hub.patches.driveTurnResult(initial, child, assertCaptured);\n            assertCaptured();\n            if (!this.session.typedDownloads.transferred(captured)) throw new Error("signed-download-custody-changed");\n          }')
 t=rep(t, 'import { ReservationPollLanes } from "../../🛤️poll-lanes/🟦️.ts";', 'import { ReservationPollLanes } from "../../🛤️poll-lanes/🟦️.ts";\nimport { SignedDownloadCustody } from "../../🗃️state/📦️typed-download.ts";')
 t=rep(t, '  const session = {\n    pendingUiPatch:null,viewRefresh:null,child,closed:false,pollTail:Promise.resolve(),turnTail:Promise.resolve(),', '  const typedDownloads = new SignedDownloadCustody(), lifetime = {};\n  typedDownloads.capture({receiver:0,operation:18446744073709551615n,generation:9n,sequence:2,attempt:3}, new TextEncoder().encode(JSON.stringify(["test", "image/png", "identity", 3])), child, lifetime);\n  const session = {\n    typedDownloads,lifetime,pendingUiPatch:null,viewRefresh:null,child,closed:false,pollTail:Promise.resolve(),turnTail:Promise.resolve(),')
 w=rep(w, 'if (this.session.child !== child || this.session.closed) throw new Error("typed-download-owner-retired");', 'if (this.session.child !== child || this.session.lifetime !== captured.lifetime || this.session.closed) throw new Error("typed-download-owner-retired");')
 t += '''

test("terminal custody retries wake, releases capacity and replays only the exact captured lifetime", async () => {
  const child = {}, lifetime = {}, typedDownloads = new SignedDownloadCustody();
  const session = {typedDownloads,lifetime,child,closed:false,pendingUiPatch:null,viewRefresh:null,turnTail:Promise.resolve(),pollTail:Promise.resolve(),lease:{fields:()=>({scope:fixture.owner.scope,surface:{surfaceId:fixture.owner.verifiedSurfaceId,windowKindId:"terrain"}})},renderedSurfaceRevisions:new Map([["terrain",3]]),generation:BigInt(fixture.owner.activationGeneration),lastActionSequence:0};
  let calls=0, wakes=0, fail=true;
  const hub = {session,backbone:{assertDocumentOwnerCurrent(){}},lanes:{async enqueueTurn(run:()=>Promise<unknown>){return run()},async invokeTypedDownload(){calls++;return {refusal:null,outcome:{tag:"complete"}}},async invokePoll(){wakes++;if(fail){fail=false;throw Error("wake failed")}return {}}},patches:{async driveTurnResult(){}}} as unknown as ConstructorParameters<typeof ReservationActionDispatch>[0];
  const dispatch=new ReservationActionDispatch(hub), metadata=new TextEncoder().encode(JSON.stringify(["x","image/png","identity",0]));
  let sequence=0;
  const request=(operation:number) => parseBrowserActorActionRequestV1({...fixture.owner,actionSequence:++sequence,kind:"browser-actor-action",payload:{kind:"typed-download",action:"read",origin:{receiver:0,operation:String(operation),generation:"9",sequence:2,attempt:3}}});
  for(let operation=1;operation<=40;operation++) {
    typedDownloads.capture({receiver:0,operation:BigInt(operation),generation:9n,sequence:2,attempt:3},metadata,child,lifetime);
    if(operation===1) { expect((await dispatch.dispatchAction(request(operation))).outcome).toBe("rejected"); expect(typedDownloads.size).toBe(1); }
    const result=await dispatch.dispatchAction(request(operation));
    expect(result.typedDownload?.result).toEqual({tag:"complete"});
    expect(typedDownloads.size).toBe(0);
  }
  expect(calls).toBe(40); expect(wakes).toBe(41);
  expect((await dispatch.dispatchAction(request(40))).typedDownload?.result).toEqual({tag:"complete"});
  expect(calls).toBe(40); expect(wakes).toBe(41);
  session.lifetime={};
  expect((await dispatch.dispatchAction(request(40))).outcome).toBe("rejected");
  expect(calls).toBe(40);
});
'''
 new={action:a,worker:w,schema:s,test:t,custody:c}
 patch="".join("".join(difflib.unified_diff(old[p].splitlines(True),new[p].splitlines(True),fromfile="a/"+p,tofile="b/"+p)) for p in old)
 (T/"typed-download-signed-batch-dec13.guarded.patch").write_text(patch)
 (T/"typed-download-signed-batch-dec13.guards.json").write_text(json.dumps({p:hashlib.sha256(v.encode()).hexdigest() for p,v in old.items()},ensure_ascii=False,indent=2)+"\n")
 print("patch",hashlib.sha256(patch.encode()).hexdigest(),"paths",len(old))
 if len(__import__("sys").argv)>1:
  out=Path(__import__("sys").argv[1]);out.mkdir(parents=True,exist_ok=True)
  (out/"custody.ts").write_text(c)
  (out/"dispatch.ts").write_text(w)
  (out/"test.ts").write_text(t)

