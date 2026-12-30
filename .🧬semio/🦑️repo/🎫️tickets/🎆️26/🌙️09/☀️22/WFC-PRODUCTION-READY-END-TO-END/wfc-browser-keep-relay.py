from pathlib import Path
src=Path('🧰️framework/🛍️products/💻️os/🔨️modules')
r=src/'📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary'
vault=r/'🗄️browser-documents/💾️keep/🟦️.ts'
s=vault.read_text()
s=s.replace('  archive(): Promise<Uint8Array>;','  archive(): Promise<Uint8Array>;\n  retainReferences?(key: string, archive: Uint8Array): Promise<readonly string[]>;')
s=s.replace('    let stored = false;','    let stored = false, retained = false;')
s=s.replace('''        const result = await store.write(key, archive, null, { epoch: binding.epoch, schema: options.schema, name: options.name.trim() || documentId });''','''        retained = options.retainReferences !== undefined;
        const references = await options.retainReferences?.(key, archive);
        requireCurrent();
        const result = await store.write(key, archive, null, {
          epoch: binding.epoch,
          schema: options.schema,
          name: options.name.trim() || documentId,
          ...(references?.length ? { references } : {}),
        });''')
old='''      if (attached) {
        const { binding, receipt } = attached;
        await Promise.resolve().then(() => options.close(receipt)).catch(reportKeepCleanup);
        await writers.release(binding).catch(reportKeepCleanup);
      }
      if (stored) {
        await library.remove(key).catch(reportKeepCleanup);
        await library.purge(key).catch(reportKeepCleanup);
      }
      throw error;'''
new='''      const failures: unknown[] = [];
      const rollback = async (step: () => void | Promise<void>) => {
        try { await step(); } catch (failure) { failures.push(failure); }
      };
      if (attached) {
        const { binding, receipt } = attached;
        await rollback(() => options.close(receipt));
        await rollback(() => writers.release(binding));
      }
      if (stored) await rollback(() => library.remove(key));
      if (stored || retained) await rollback(() => library.purge(key));
      if (failures.length) throw new AggregateError([error, ...failures], "browser-document.rollback-failed");
      throw error;'''
assert s.count(old)==1
s=s.replace(old,new).split('\nfunction reportKeepCleanup')[0].rstrip()+'\n'
vault.write_text(s)
p=r/'🪝️shell/🟦️.tsx'; s=p.read_text()
assert '../📛️name/🟦️.ts' in s
s=s.replace('../📛️name/🟦️.ts','../🗄️browser-documents/🏷️name/🟦️.ts')
anchor='import { browserDocumentWritersV1 }'
assert s.count(anchor)==1
s=s.replace(anchor,'import { createBrowserDocumentKeepV1, type BrowserDocumentKeepV1 } from "../🗄️browser-documents/💾️keep/🟦️.ts";\n'+anchor)
old='''    let live = true, stop = (): void => {};
    void browserSession().then(({ library }) => {
      if (live) stop = observeBrowserDocumentNameV1(library, key, name => setEntry({ key, name }));
    }, () => { if (live) setEntry(null); });
    return () => { live = false; stop(); };'''
new='''    return observeBrowserDocumentNameV1(key, async () => (await browserSession()).library, name => setEntry({ key, name: name ?? null }));'''
assert s.count(old)==1; s=s.replace(old,new)
start=s.index('export async function keepInBrowserV1<T>')
end=s.index('\n/** 📥️ Keeps a program an imported',start)
s=s[:start]+'''export async function keepInBrowserV1<T>(port: BrowserDocumentKeepV1<T> & Readonly<{ handle: PluginWasmHandle; app: AppDefinition }>): Promise<T> {
  const { receipt } = await createBrowserDocumentKeepV1(browserSession, browserDocumentWritersV1)({
    ...port,
    async retainReferences(key, archive) {
      if (!archiveDeclaresByteFilesV1(port.app)) return [];
      const declared = await readArchiveByteReferencesV1(port.handle, port.instanceId, decodeDocumentArchiveBytes(archive), port.signal);
      const line = storedReferenceLine(declared);
      return line === null ? [] : keepBrowserImagesV1(archiveByteFileStoreV1(), key, [line], port.signal);
    },
  });
  return receipt;
}
'''+s[end:]
old='''    boundStart();
    setTimeout(() => void attachBrowserProgramV1(next, opened.handle, opened.app, opened.instanceId, opened.documentId, opened.key, opened.role, new AbortController().signal).then(
      (receipt) => receipt === null ? publish({ shown: true }) : shown(opened.key, { ...opened, receipt }),
      (error: unknown) => { console.error("[os-shell] the startup document could not be bound", error); publish({ shown: true }); },
    ).finally(() => { starting = false; }), 0);'''
new='''    const complete = boundStart;
    const current = () => host?.instance?.() === opened.instanceId && (host.currentProgram?.(opened.handle, opened.app, opened.instanceId) ?? true);
    setTimeout(() => void attachBrowserProgramV1(next, opened.handle, opened.app, opened.instanceId, opened.documentId, opened.key, opened.role, new AbortController().signal).then(
      (receipt) => {
        if (!current()) { if (receipt !== null) next.close(receipt); return; }
        if (receipt === null) publish({ shown: true });
        else shown(opened.key, { ...opened, receipt });
      },
      (error: unknown) => { console.error("[os-shell] the startup document could not be bound", error); if (current()) publish({ shown: true }); },
    ).finally(() => { complete(); starting = false; }), 0);'''
assert s.count(old)==1; s=s.replace(old,new)
old='''    const key = chosen?.id ?? await library.create("", schema), { role } = await (await browserSession()).tab.claim(key);
    opened = { id: key, name: chosen?.name ?? "" };'''
new='''    const key = chosen?.id ?? await library.create("", schema);
    const claim = await (await browserSession()).tab.claim(key);
    const role = claim.role, epoch = claim.role === "editor" ? claim.epoch : undefined;
    opened = { id: key, name: chosen?.name ?? "" };'''
assert s.count(old)==1; s=s.replace(old,new)
old='''      const born = encodeDocumentArchiveBytes(await handle.readAppDocumentArchive(instanceId, signal)), written = await store.write(key, born, null, { schema });'''
new='''      if (epoch === undefined) throw new Error("browser-document.open-elsewhere");
      const born = encodeDocumentArchiveBytes(await handle.readAppDocumentArchive(instanceId, signal)), written = await store.write(key, born, null, { schema, epoch });'''
assert s.count(old)==1; s=s.replace(old,new)
p.write_text(s)
p=r.parent/'🏛️ShellHost/⚡️host-effects/🗿️artifact-request-effect/🌉️bridge/🟦️.ts';s=p.read_text();old='handle: handleOf(instance), instanceId: instance.instanceId, name: instance.name, schema, signal, current:'
assert s.count(old)==1;s=s.replace(old,'handle: handleOf(instance), app: session.app, instanceId: instance.instanceId, name: instance.name, schema, signal, current:');p.write_text(s)
p=src/'🏪️store/🌐️browser-store/🟦️.ts';s=p.read_text()
if 'name:about.name??""' not in s:
 old='about?:Readonly<{schema?:string;references?:readonly string[];epoch?:number}>'
 assert s.count(old)==1
 s=s.replace(old,'about?:Readonly<{schema?:string;name?:string;references?:readonly string[];epoch?:number}>').replace('at:savedAt,name:"",schema:about.schema??""','at:savedAt,name:about.name??"",schema:about.schema??""')
 p.write_text(s)
