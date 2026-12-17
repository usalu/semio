from pathlib import Path
import io,json,tarfile
framework=Path('🧰️framework');os=framework/'🛍️products/💻️os/🔨️modules';core=framework/'🔨️modules'
schema=next(os.rglob('🎯️action-handoff/🧬️schema/🔣️.json'));handoff=next(core.rglob('🎯️action-handoff/🟦️.ts'));mailbox=next(core.rglob('🎯️action-handoff/📮️requests/🟦️.ts'));lanes=next(os.rglob('🧷️actor-reservation/🛤️poll-lanes/🟦️.ts'));dispatch=next(os.rglob('🧷️actor-reservation/🎯️action-dispatch/🟦️.ts'));module=next(os.rglob('🌐️browser-bundle/🧩️actor-module/🟦️.ts'))
paths=(schema,handoff,mailbox,lanes,dispatch,module);before={p:p.read_bytes() for p in paths};stamps={p:p.stat().st_mtime_ns for p in paths};changes={}
def sub(s,old,new):assert s.count(old)==1,(old[:120],s.count(old));return s.replace(old,new)
doc=json.loads(before[schema]);defs=doc['definitions'];assert json.dumps(doc,ensure_ascii=False,indent=2)+'\n'==before[schema].decode()
defs['payload']['oneOf'].append({'type':'object','additionalProperties':False,'required':['kind','operationId','offset','length','action'],'properties':{'kind':{'const':'mounted-download'},'operationId':{'$ref':'#/definitions/downloadOperationId'},'offset':{'$ref':'#/definitions/u64Decimal'},'length':{'type':'integer','minimum':0,'maximum':4096},'action':{'enum':['read','acknowledge','close','cancel']}}})
defs['mountedDownloadResult']={'type':'object','additionalProperties':False,'required':['operationId','chunk','acknowledged','sourceClosed'],'properties':{'operationId':{'$ref':'#/definitions/downloadOperationId'},'chunk':{'oneOf':[{'type':'null'},{'type':'object','additionalProperties':False,'required':['offset','bytes','outputClosed'],'properties':{'offset':{'$ref':'#/definitions/u64Decimal'},'bytes':{'oneOf':[{'type':'null'},{'type':'array','minItems':1,'maxItems':4096,'items':{'type':'integer','minimum':0,'maximum':255}}]},'outputClosed':{'type':'boolean'}}}]},'acknowledged':{'type':'boolean'},'sourceClosed':{'type':'boolean'}}}
result=defs['result']['allOf'][1];result['properties']['mountedDownload']={'$ref':'#/definitions/mountedDownloadResult'}
result['allOf'].append({'if':{'required':['mountedDownload']},'then':{'properties':{'outcome':{'const':'guest-applied'},'mutationCount':{'const':0},'commit':{'type':'null'},'hostEffects':{'type':'array','maxItems':0},'historyPatches':{'type':'array','maxItems':0}}}});result['allOf'].append({'not':{'required':['downloadChunk','mountedDownload']}});changes[schema]=json.dumps(doc,ensure_ascii=False,indent=2)+'\n'
s=before[handoff].decode();s=sub(s,'  | { readonly kind: "segmented-download"; readonly operationId: string };','  | { readonly kind: "segmented-download"; readonly operationId: string }\n  | { readonly kind: "mounted-download"; readonly operationId: string; readonly offset: string; readonly length: number; readonly action: "read" | "acknowledge" | "close" | "cancel" };')
s=sub(s,'  readonly downloadChunk?: { readonly operationId: string; readonly bytes: readonly number[] | null };','  readonly downloadChunk?: { readonly operationId: string; readonly bytes: readonly number[] | null };\n  readonly mountedDownload?: { readonly operationId: string; readonly chunk: { readonly offset: string; readonly bytes: readonly number[] | null; readonly outputClosed: boolean } | null; readonly acknowledged: boolean; readonly sourceClosed: boolean };')
anchor='  const record = object(value, "browserActorAction.payload", ["bytes", "kind"]);'
branch='''  if (value !== null && typeof value === "object" && "kind" in value && value.kind === "mounted-download") {
    const record = object(value, "browserActorAction.payload", ["kind", "operationId", "offset", "length", "action"]);
    if (record.action !== "read" && record.action !== "acknowledge" && record.action !== "close" && record.action !== "cancel") throw new Error("browserActorAction.payload.action: invalid");
    return { kind: "mounted-download", operationId: downloadOperationId(record.operationId, "browserActorAction.payload.operationId"), offset: decimalU64(record.offset, "browserActorAction.payload.offset"), length: natural(record.length, "browserActorAction.payload.length", 0, SEGMENTED_DOWNLOAD_CONTRACT.chunkBytes), action: record.action };
  }
''';s=sub(s,anchor,branch+anchor)
s=sub(s,'["reason", "downloadChunk"]','["reason", "downloadChunk", "mountedDownload"]')
anchor='  return {\n    kind: "browser-actor-action-result",'
branch='''  let mountedDownload: BrowserActorActionResultV1["mountedDownload"];
  if (Object.hasOwn(source, "mountedDownload")) {
    if (downloadChunk !== undefined || source.outcome !== "guest-applied" || mutationCount !== 0 || commit !== null || hostEffects.length !== 0 || historyPatches.length !== 0) throw new Error("browserActorActionResult.mountedDownload: invalid publication");
    const result = object(source.mountedDownload, "browserActorActionResult.mountedDownload", ["operationId", "chunk", "acknowledged", "sourceClosed"]);
    if (typeof result.acknowledged !== "boolean" || typeof result.sourceClosed !== "boolean") throw new Error("browserActorActionResult.mountedDownload: invalid receipt");
    let chunk: NonNullable<BrowserActorActionResultV1["mountedDownload"]>["chunk"] = null;
    if (result.chunk !== null) {
      const value = object(result.chunk, "browserActorActionResult.mountedDownload.chunk", ["offset", "bytes", "outputClosed"]);
      if (typeof value.outputClosed !== "boolean") throw new Error("browserActorActionResult.mountedDownload.chunk: invalid closure");
      chunk = { offset: decimalU64(value.offset, "browserActorActionResult.mountedDownload.chunk.offset"), bytes: value.bytes === null ? null : bytes(value.bytes, "browserActorActionResult.mountedDownload.chunk.bytes", SEGMENTED_DOWNLOAD_CONTRACT.chunkBytes), outputClosed: value.outputClosed };
    }
    mountedDownload = { operationId: downloadOperationId(result.operationId, "browserActorActionResult.mountedDownload.operationId"), chunk, acknowledged: result.acknowledged, sourceClosed: result.sourceClosed };
  }
''';s=sub(s,anchor,branch+anchor);s=sub(s,'    ...(downloadChunk === undefined ? {} : { downloadChunk }),','    ...(downloadChunk === undefined ? {} : { downloadChunk }),\n    ...(mountedDownload === undefined ? {} : { mountedDownload }),');changes[handoff]=s
s=before[mailbox].decode();anchor='  /** 📊️ Requests not yet settled:'
method='''  /** 📥️ Advances one paid mounted download turn on the same actor lifetime. */
  async mountedDownloadStep(owner: Omit<BrowserActorActionOwnerV1, "actionSequence">, operationId: bigint, offset: bigint, length: number, action: "read" | "acknowledge" | "close" | "cancel"): Promise<{ chunk?: { offset: bigint; bytes?: Uint8Array; outputClosed: boolean }; acknowledged: boolean; sourceClosed: boolean }> {
    const result = await this.dispatchRequest(actionSequence => parseBrowserActorActionRequestV1({ ...owner, actionSequence, kind: "browser-actor-action", payload: { kind: "mounted-download", operationId: operationId.toString(), offset: offset.toString(), length, action } }));
    const receipt = result.mountedDownload!;
    return { chunk: receipt.chunk === null ? undefined : { offset: BigInt(receipt.chunk.offset), bytes: receipt.chunk.bytes === null ? undefined : Uint8Array.from(receipt.chunk.bytes), outputClosed: receipt.chunk.outputClosed }, acknowledged: receipt.acknowledged, sourceClosed: receipt.sourceClosed };
  }

''';s=sub(s,anchor,method+anchor)
old='      if (payload.kind === "segmented-download" ? result.downloadChunk?.operationId !== payload.operationId : result.downloadChunk !== undefined) return false;'
new='''      if (payload.kind === "segmented-download" ? result.downloadChunk?.operationId !== payload.operationId || result.mountedDownload !== undefined : result.downloadChunk !== undefined) return false;
      if (payload.kind === "mounted-download") {
        const receipt = result.mountedDownload;
        if (receipt?.operationId !== payload.operationId || (receipt.chunk !== null && (receipt.chunk.offset !== payload.offset || (receipt.chunk.bytes?.length ?? 0) > payload.length))) return false;
      } else if (result.mountedDownload !== undefined) return false;''';s=sub(s,old,new);changes[mailbox]=s
s=before[lanes].decode();s=sub(s,'name: "startJob" | "stepJob" | "cancelJob" | "takeSegmentedDownloadChunk"','name: "startJob" | "stepJob" | "cancelJob" | "takeSegmentedDownloadChunk" | "mountedDownloadStep"')
anchor='  /** 🧵️ Drives every spawned job'
method='''  /** 📥️ Advances one funded mounted download on this child's serialized jobs lane. */
  async invokeMountedDownloadStep(child: DocumentBrowserActorChild, instanceId: number, operationId: bigint, offset: bigint, length: number, action: "read" | "acknowledge" | "close" | "cancel", assertCurrent: () => void): Promise<{ chunk?: { offset: bigint; bytes?: Uint8Array; outputClosed: boolean }; acknowledged: boolean; sourceClosed: boolean }> {
    const operation = admitSegmentedDownloadOperationId(operationId, instanceId);
    const value: unknown = await this.invokeJobs(child, "mountedDownloadStep", [instanceId, operation, offset, length, action], () => {
      if (this.session.closed || this.session.child !== child) throw new Error("segmented-download-owner-retired");
      assertCurrent();
    });
    if (!childRecord(value, ["chunk", "acknowledged", "sourceClosed"]) || typeof value.acknowledged !== "boolean" || typeof value.sourceClosed !== "boolean") throw new Error("mounted-download.invalid-reply");
    if (value.chunk === undefined) return { chunk: undefined, acknowledged: value.acknowledged, sourceClosed: value.sourceClosed };
    if (!childRecord(value.chunk, ["offset", "bytes", "outputClosed"]) || typeof value.chunk.offset !== "bigint" || value.chunk.offset !== offset || typeof value.chunk.outputClosed !== "boolean") throw new Error("mounted-download.invalid-chunk");
    const data = value.chunk.bytes === undefined ? undefined : admitSegmentedDownloadChunk(value.chunk.bytes);
    if (data !== undefined && data.length > length) throw new Error("mounted-download.invalid-length");
    return { chunk: { offset: value.chunk.offset, bytes: data, outputClosed: value.chunk.outputClosed }, acknowledged: value.acknowledged, sourceClosed: value.sourceClosed };
  }

''';s=sub(s,anchor,method+anchor);changes[lanes]=s
s=before[dispatch].decode();s=sub(s,'payload.kind !== "segmented-download" && documentCatchingUpV1','payload.kind !== "segmented-download" && payload.kind !== "mounted-download" && documentCatchingUpV1')
anchor='        const publication: BrowserActorActionPublication ='
branch='''        if (payload.kind === "mounted-download") {
          invoked = true;
          const result = await this.hub.lanes.invokeMountedDownloadStep(child, request.instanceId, BigInt(payload.operationId), BigInt(payload.offset), payload.length, payload.action, () => this.hub.backbone.assertDocumentOwnerCurrent());
          return { ...browserActorActionDisposition(request, "guest-applied", 0, null), mountedDownload: { operationId: payload.operationId, chunk: result.chunk === undefined ? null : { offset: result.chunk.offset.toString(), bytes: result.chunk.bytes === undefined ? null : Array.from(result.chunk.bytes), outputClosed: result.chunk.outputClosed }, acknowledged: result.acknowledged, sourceClosed: result.sourceClosed } };
        }
''';s=sub(s,anchor,branch+anchor);changes[dispatch]=s
s=before[module].decode();old='["jobs.cancelJob", args => driver().cancelJob(args[0])]';new='["jobs.cancelJob", args => driver().cancelJob(args[0])], ["jobs.mountedDownloadStep", args => driver().mountedDownloadStep(args[0], args[1], args[2], args[3], args[4])]';s=sub(s,old,new);changes[module]=s
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/mounted-download-action-pre-20261213T2150Z.tar.gz');assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    for p,b in before.items():
        info=tarfile.TarInfo(str(p));info.size=len(b);info.mtime=p.stat().st_mtime;dest.addfile(info,io.BytesIO(b))
assert all(p.read_bytes()==b and p.stat().st_mtime_ns==stamps[p] for p,b in before.items())
for p,s in changes.items():p.write_text(s)
print('installed funded mounted-download action across schema and actor service',backup)
