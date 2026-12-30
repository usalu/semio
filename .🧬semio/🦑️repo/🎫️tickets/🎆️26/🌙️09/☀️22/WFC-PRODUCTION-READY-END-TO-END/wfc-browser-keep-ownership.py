from pathlib import Path
root=Path('🧰️framework/🛍️products/💻️os/🔨️modules')
r=root/'📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary'
base=r/'🗄️browser-documents'
p=base/'💾️keep/🟦️.ts'
p.parent.mkdir(parents=True,exist_ok=True)
p.write_text('''import type { PersistenceBinding } from "@semio-tech/framework/backbone";
import type { BrowserStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import type { BrowserLibraryV1 } from "../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import type { createBrowserDocumentWritersV1 } from "../🎟️writers/🟦️.ts";

export type BrowserDocumentBindingV1 = Extract<PersistenceBinding, { kind: "browser" }>;

export type BrowserDocumentKeepV1<Receipt> = Readonly<{
  handle: object;
  instanceId: number;
  name: string;
  schema: string;
  signal: AbortSignal;
  current(): boolean;
  identity(): Promise<string | null>;
  archive(): Promise<Uint8Array>;
  attach(documentId: string, binding: BrowserDocumentBindingV1): Promise<Receipt | null>;
  close(receipt: Receipt): void | Promise<void>;
}>;

type KeepSession = Readonly<{
  store: Pick<BrowserStoreV1, "write">;
  library: Pick<BrowserLibraryV1, "remove" | "purge">;
}>;

/** 🚩️ Uses the browser store when enabled and no native folder owns the document. */
export function shellBrowserDocumentsV1(flag: string | undefined, dataDirectory?: string): boolean {
  return flag === "1" && (!dataDirectory || dataDirectory === "/@browser" || dataDirectory.startsWith("/@browser/"));
}

/** 💾️ Writes a named checkpoint under the live tab claim and retires it if attachment fails. */
export function createBrowserDocumentKeepV1(session: () => Promise<KeepSession>, writers: ReturnType<typeof createBrowserDocumentWritersV1>) {
  return async function keep<Receipt>(options: BrowserDocumentKeepV1<Receipt>): Promise<Readonly<{ key: string; receipt: Receipt }>> {
    const requireCurrent = () => {
      options.signal.throwIfAborted();
      if (!options.current()) throw new Error("browser-document.program-retired");
    };
    requireCurrent();
    const documentId = await options.identity();
    requireCurrent();
    if (!documentId) throw new Error("browser-document.identity-unavailable");
    const archive = await options.archive();
    const { store, library } = await session();
    requireCurrent();
    const key = crypto.randomUUID();
    let attached: { binding: BrowserDocumentBindingV1; receipt: Receipt } | undefined;
    let stored = false;
    try {
      const receipt = await writers.open(key, options, options.signal, async (binding) => {
        requireCurrent();
        if (binding.epoch === undefined) throw new Error("browser-document.writer-unavailable");
        const result = await store.write(key, archive, null, { epoch: binding.epoch, schema: options.schema, name: options.name.trim() || documentId });
        if (!result.ok) throw new Error(`browser-document.not-stored: ${result.reason}`);
        stored = true;
        requireCurrent();
        const receipt = await options.attach(documentId, binding);
        if (receipt !== null) attached = { binding, receipt };
        return receipt;
      });
      if (receipt === null) throw new Error("browser-document.attachment-refused");
      requireCurrent();
      return { key, receipt };
    } catch (error) {
      if (attached) {
        const { binding, receipt } = attached;
        await Promise.resolve().then(() => options.close(receipt)).catch(reportKeepCleanup);
        await writers.release(binding).catch(reportKeepCleanup);
      }
      if (stored) {
        await library.remove(key).catch(reportKeepCleanup);
        await library.purge(key).catch(reportKeepCleanup);
      }
      throw error;
    }
  };
}

function reportKeepCleanup(error: unknown): void {
  console.error("[os-shell] browser document retirement failed", error);
}
''')
def sub(p, old, new):
    s=p.read_text()
    assert s.count(old)==1, (p,old,s.count(old))
    p.write_text(s.replace(old,new,1))
p=root/'🏪️store/🌐️browser-store/🟦️.ts'
sub(p,'about?:Readonly<{schema?:string;references?:readonly string[];epoch?:number}>','about?:Readonly<{schema?:string;name?:string;references?:readonly string[];epoch?:number}>')
sub(p,'at:savedAt,name:"",schema:about.schema??""','at:savedAt,name:about.name??"",schema:about.schema??""')
p=base/'🎟️writers/🟦️.ts'
sub(p,'        const claim = await tab.claim(key);','''        if (previousEpoch !== undefined && [...(bindings.get(key)?.values() ?? [])].some(program => program.handle !== owner.handle || program.instanceId !== owner.instanceId)) {
          throw new Error("browser-document.writer-owned");
        }
        const claim = await tab.claim(key);''')
sub(p,'''            for (const [held, program] of live) {
              if (held.epoch !== epoch || program.handle === owner.handle && program.instanceId === owner.instanceId) live.delete(held);
            }''','''            for (const held of live.keys()) if (held.epoch !== epoch) live.delete(held);''')
p=base/'🟦️.ts'
sub(p,'createBrowserDocumentWritersV1(browserDocumentTabV1)','createBrowserDocumentWritersV1(() => browserDocumentTabV1())')
sub(p,'import { browserDocumentTabV1 }','export { keepInBrowserV1 } from "../🪝️shell/🟦️.tsx";\nexport { shellBrowserDocumentsV1 } from "./💾️keep/🟦️.ts";\n\nimport { browserDocumentTabV1 }')
p=r/'🪝️shell/🟦️.tsx'
sub(p,'import { observeBrowserDocumentNameV1 }', '''import { browserDocumentWritersV1 } from "../🗄️browser-documents/🟦️.ts";
import { createBrowserDocumentKeepV1, type BrowserDocumentBindingV1, type BrowserDocumentKeepV1 } from "../🗄️browser-documents/💾️keep/🟦️.ts";
export { shellBrowserDocumentsV1 } from "../🗄️browser-documents/💾️keep/🟦️.ts";
import { observeBrowserDocumentNameV1 }''')
sub(p,'''/** 🚩️ Whether this build keeps documents in the browser. */
export const shellBrowserDocumentsV1 = (flag: string | undefined): boolean => flag === "1";

''','')
sub(p,'attach(handle: PluginWasmHandle, app: AppDefinition, instanceId: number, documentId: string, key: string)', 'attach(handle: PluginWasmHandle, app: AppDefinition, instanceId: number, documentId: string, binding: BrowserDocumentBindingV1)')
sub(p,'''      if (role === "editor") await (await browserSession()).tab.claim(key);
      receipt = await host.attach(handle, app, instanceId, documentId, key);''','''      const attach = (binding: BrowserDocumentBindingV1) => host.attach(handle, app, instanceId, documentId, binding);
      receipt = role === "editor"
        ? await browserDocumentWritersV1.open(key, { handle, instanceId }, task.signal, attach)
        : await attach({ kind: "browser", dataClass: "persistedLocalOnly", key });''')
s=p.read_text()
start=s.index('/** 🆕️ A document a program')
end=s.index('/** 💽️ Stores the open document',start)
s=s[:start]+'''const keepBrowserDocument = createBrowserDocumentKeepV1(browserSession, browserDocumentWritersV1);

/** 🆕️ Keeps a document the program created using the same binding as the library. */
export async function keepInBrowserV1(port: BrowserDocumentKeepV1<ShellDocumentReceiptV1> & Readonly<{ handle: PluginWasmHandle }>): Promise<ShellDocumentReceiptV1> {
  openingStateV1.begin();
  try {
    const { key, receipt } = await keepBrowserDocument(port);
    const opened: ActiveDocument = { handle: port.handle, instanceId: port.instanceId, role: "editor", receipt };
    shown(key, opened);
    watchLaterOpeningV1(key, port.name, opened, renewSignsV1(openingFaultV1("later"), START_WATCH_V1.switchCalm));
    return receipt;
  } catch (error) {
    openingStateV1.end();
    throw error;
  }
}

/** 📥️ Keeps a program an imported document file brought in as a stored document of its own and makes it the shown one. */
export async function keepImportedProgramV1(handle: PluginWasmHandle, app: AppDefinition, instanceId: number, name: string, signal: AbortSignal): Promise<boolean> {
  const bound = host, schema = app.io?.artifactSchema;
  if (bound === null || !schema || !handle.readAppDocumentArchive) return false;
  await keepInBrowserV1({
    handle, instanceId, name, schema, signal,
    current: () => host === bound,
    identity: async () => (await handle.readAppDocumentIdentity(instanceId)).parent_document_id,
    archive: async () => encodeDocumentArchiveBytes(await handle.readAppDocumentArchive!(instanceId, signal)),
    attach: (documentId, binding) => bound.attach(handle, app, instanceId, documentId, binding),
    close: (receipt) => bound.close(receipt),
  });
  return true;
}

'''+s[end:]
s=s.replace('document.receipt = await bound.attach(handle, app, instanceId, previous, id) ?? undefined;', '''document.receipt = await browserDocumentWritersV1.open(id, { handle, instanceId }, new AbortController().signal,
      binding => bound.attach(handle, app, instanceId, previous, binding)) ?? undefined;''')
s=s.replace('await keepInBrowserV1({ handle, instanceId, name, schema, signal, identity, archive, attach: (documentId, key) => bound.attach(handle, app, instanceId, documentId, key) });', '''await keepInBrowserV1({
      handle, instanceId, name, schema, signal, identity, archive,
      current: () => active === document && host === bound,
      attach: (documentId, binding) => bound.attach(handle, app, instanceId, documentId, binding),
      close: (receipt) => bound.close(receipt),
    });''')
p.write_text(s)
p=r.parent/'🏛️ShellHost/⚡️host-effects/🗿️artifact-request-effect/🌉️bridge/🟦️.ts'
sub(p,'handle: handleOf(instance), app: session.app, instanceId: instance.instanceId, name: instance.name, schema, signal, current:', 'handle: handleOf(instance), instanceId: instance.instanceId, name: instance.name, schema, signal, current:')
