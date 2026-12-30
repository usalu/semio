import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { BROWSER_STORE_POLICY_V1, createBrowserStoreV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import { openIndexedRecordStoreV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts";
import { documentsForShellV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx";
import { BROWSER_LAST_DOCUMENT_KEY_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧭️session/🟦️.ts";

const id = "saved-drawing", schema = "s.draw.drawing";
const archive = encodeDocumentArchiveBytes({ parent_pack: Uint8Array.of(18, 52, 86), parent_spr: new Uint8Array(), members: [] });
let finish!: () => void, began!: () => void, destroyed = 0;
const started = new Promise<void>(resolve => { began = resolve; });
const paused = new Promise<void>(resolve => { finish = resolve; });

async function setup(locale: string) {
  const store = await createBrowserStoreV1(await openIndexedRecordStoreV1(), { channel: new BroadcastChannel(BROWSER_STORE_POLICY_V1.name) });
  await store.create(id, "Saved drawing", schema);
  const write = await store.write(id, archive, null, { schema });
  if (!write.ok) throw Error("fixture archive write refused");
  const canvas = document.createElement("canvas"); canvas.width = 2; canvas.height = 1;
  const context = canvas.getContext("2d")!; context.fillStyle = "rgb(210,40,30)"; context.fillRect(0, 0, 2, 1);
  const image = await new Promise<Blob>((resolve, reject) => canvas.toBlob(blob => blob ? resolve(blob) : reject(Error("PNG encode failed")), "image/png"));
  const head = await store.savedSnapshot(id);
  if (!head || !await store.setThumbnailForHead(id, head.head, new Uint8Array(await image.arrayBuffer()))) throw Error("fixture thumbnail write refused");
  localStorage.setItem(BROWSER_LAST_DOCUMENT_KEY_V1, id);
  const handle = {
    pluginId: "fixture", createApp: async () => 1, destroyApp: async () => { destroyed++; },
    readAppDocumentArchive: async () => ({}), readAppDocumentIdentity: async () => ({ app_instance_id: 1, parent_document_id: "native", base_revision: 0n }),
    loadAppDocumentArchive: async (_id: number, _archive: unknown, _signal: AbortSignal, progress: (value: { completed: number; total: number }) => void) => { progress({ completed: 12345, total: 0 }); began(); await paused; },
  };
  const app = { id: "s.draw.drawing@1/*#editor", io: { artifactSchema: schema, ports: [] } };
  const shell = documentsForShellV1({});
  const opening = shell.shellBrowserStartupV1(true, handle as never, app as never, [app] as never, locale);
  await started;
  const newer = encodeDocumentArchiveBytes({ parent_pack: Uint8Array.of(9, 8, 7), parent_spr: new Uint8Array(), members: [] });
  Object.assign(window, { stillFixture: { finish, result: () => opening, destroyed: () => destroyed, read: async () => Array.from((await store.read(id))!.bytes), expected: Array.from(archive), newer: Array.from(newer), advance: async () => { const result = await store.write(id, newer, head.head.revision); if (!result.ok) throw Error("fixture newer head refused"); } } });
}
Object.assign(window, { setupStillFixture: setup });
