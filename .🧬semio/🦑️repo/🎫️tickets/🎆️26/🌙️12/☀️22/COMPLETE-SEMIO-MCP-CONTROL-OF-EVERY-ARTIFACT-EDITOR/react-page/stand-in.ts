/** 🎭️ A program that owns the real Note manifest and answers every shell call with an empty document. It proves the shell, not the Note editor. */
import descriptor from "@page/hub/🧩️compositions/🗒️note/🧩️component/🔣️.json";

const leaf = { kind: "leaf", width: "hug", height: "hug" };
const text = (key: string) => ({
  key, component: { type: "text", value: `stand-in ${key}`, emphasize: null, dataAttributes: null }, layout: leaf,
  style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, activity: "idle", disabled: false,
  accessibility: { label: null, description: null, live: "off", shortcut: null, hidden: false }, bindings: [], menu: null, children: [],
});
const missing: string[] = ((globalThis as Record<string, unknown>).standInMissing = []) as never;
let instances = 0;

export async function loadPluginModule(pluginId: string) {
  const subscribe = () => () => {};
  const handle: Record<string, unknown> = {
    pluginId, manifest: descriptor.manifest,
    createApp: async () => ++instances, destroyApp: async () => {}, dispose: async () => {},
    refreshUi: async (_instance: number, request: { windows: { key: string }[] }) => ({ windows: request.windows.map(({ key }) => ({ key, hash: "stand-in", value: text(key) })) }),
    acquireOwnedUiSurface: () => undefined, contextMenu: async () => [], documentPack: () => null,
    handleAction: async () => ({}), handleCommand: async () => ({}), readHistory: async () => ({ cursor: 0, upserts: [] }),
    readAppDocumentIdentity: async () => ({ app_instance_id: 1, parent_document_id: null, base_revision: 0n }),
    takeSegmentedDownloadChunk: async () => undefined, readConflicts: async () => [], readWindowConfigPacks: async () => [], setMergePolicy: async () => {}, pushPresence: async () => {},
    subscribeOperationDiagnostics: subscribe, subscribeOperationFaults: subscribe, subscribeOperationCompletions: subscribe, subscribeOperationProgress: subscribe,
  };
  return new Proxy(handle, {
    get: (target, name, receiver) => {
      if (typeof name === "string" && !(name in target) && name !== "then" && !missing.includes(name)) missing.push(name);
      return Reflect.get(target, name, receiver);
    },
  });
}
