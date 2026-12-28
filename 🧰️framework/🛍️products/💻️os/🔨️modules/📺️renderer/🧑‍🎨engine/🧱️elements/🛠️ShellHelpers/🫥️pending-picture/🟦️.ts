/** 🫥️ Pictures a person picked that are still on their way into a document. A surface shows each where and as large as it will
 * arrive, clearly as not imported yet, until the real layer is there, the import ends or another document is shown. Nothing of
 * it is part of the document: it is never saved, exported or edited.
 *
 * @see {@link https://html.spec.whatwg.org/multipage/imagebitmap-and-animations.html#dom-createimagebitmap createImageBitmap} */
import { fittedPictureSizeV1 } from "../📐️picture-limit/🟦️.ts";

/** 🖼️ The longest side of the decoded stand-in; the surface stretches it to the size the picture arrives at. */
export const PENDING_PICTURE_SIDE_V1 = 1024;

export type PendingPictureV1 = Readonly<{ id: number; controllerId: string; name: string; width: number; height: number; image: ImageBitmap | null; cancel: () => void; sent?: number }>;

/** ⏱️ The least time between two redraws of a transfer share. */
export const PENDING_PROGRESS_MILLISECONDS = 100;

type Entry = Omit<PendingPictureV1, "sent"> & { sent?: number; told?: number; readonly current: () => boolean; documentId?: string; baseline?: ReadonlySet<string> };

/** 🗂️ The pending pictures of one page. `see` is told the document a surface shows and the layers whose pixels it has: the first
 * sight binds a picture to that document, another document hides it, and each layer that appears after it ends the oldest one. */
export function createPendingPicturesV1() {
  const entries: Entry[] = [];
  const listeners = new Set<() => void>();
  let version = 0, next = 0;
  const changed = (): void => { version += 1; for (const listener of listeners) listener(); };
  const drop = (id: number): void => {
    const at = entries.findIndex((entry) => entry.id === id);
    if (at < 0) return;
    entries.splice(at, 1)[0]!.image?.close();
    changed();
  };
  return {
    version: (): number => version,
    subscribe(listener: () => void): () => void {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    begin(picture: Omit<PendingPictureV1, "id" | "cancel"> & Readonly<{ current: () => boolean; cancel: () => void }>): Readonly<{ id: number; drop: () => void; sent: (share: number) => void }> {
      const id = ++next;
      entries.push({ ...picture, id, cancel: () => { drop(id); picture.cancel(); } });
      changed();
      return { id, drop: () => drop(id), sent: (share) => {
        const entry = entries.find((candidate) => candidate.id === id);
        if (!entry || share <= (entry.sent ?? 0)) return;
        entry.sent = Math.min(1, share);
        const now = performance.now();
        if (entry.sent < 1 && now - (entry.told ?? -PENDING_PROGRESS_MILLISECONDS) < PENDING_PROGRESS_MILLISECONDS) return;
        entry.told = now;
        changed();
      } };
    },
    see(controllerId: string, documentId: string, layerIds: readonly string[]): void {
      let bound = false;
      for (const entry of [...entries]) {
        if (!entry.current()) drop(entry.id);
        else if (entry.controllerId === controllerId && entry.documentId === undefined) {
          entry.documentId = documentId;
          entry.baseline = new Set(layerIds);
          bound = true;
        }
      }
      for (const layer of layerIds) {
        const ended = entries.find((entry) => entry.controllerId === controllerId && entry.documentId === documentId && !entry.baseline!.has(layer));
        if (!ended) continue;
        for (const entry of entries) if (entry.controllerId === controllerId && entry.documentId === documentId) entry.baseline = new Set([...(entry.baseline ?? []), layer]);
        drop(ended.id);
      }
      if (bound) changed();
    },
    shown(controllerId: string, documentId: string): readonly PendingPictureV1[] {
      return entries.filter((entry) => entry.controllerId === controllerId && entry.documentId === documentId);
    },
  };
}

export const pendingPicturesV1 = createPendingPicturesV1();

/** 📏️ The size a PNG, JPEG, GIF or BMP file states in its first bytes; `undefined` for any other content. */
export function statedPictureSizeV1(head: Uint8Array): Readonly<{ width: number; height: number }> | undefined {
  const view = new DataView(head.buffer, head.byteOffset, head.byteLength);
  if (head.byteLength >= 24 && view.getUint32(0) === 0x89504e47) return { width: view.getUint32(16), height: view.getUint32(20) };
  if (head.byteLength >= 10 && view.getUint32(0) === 0x47494638) return { width: view.getUint16(6, true), height: view.getUint16(8, true) };
  if (head.byteLength >= 26 && view.getUint16(0) === 0x424d) return { width: view.getInt32(18, true), height: Math.abs(view.getInt32(22, true)) };
  if (head.byteLength < 4 || view.getUint16(0) !== 0xffd8) return undefined;
  for (let at = 2; at + 9 <= head.byteLength && head[at] === 0xff; ) {
    const marker = head[at + 1]!;
    if (marker >= 0xc0 && marker <= 0xcf && marker !== 0xc4 && marker !== 0xc8 && marker !== 0xcc) return { width: view.getUint16(at + 7), height: view.getUint16(at + 5) };
    at += 2 + view.getUint16(at + 2);
  }
  return undefined;
}

/** 🔎️ Bytes read to find a stated size; a JPEG states it after its metadata. */
const HEAD_BYTES = 256 * 1024;

/** 🎞️ The stand-in of `file` through the browser's own scaled decode, with the size its pixels have as displayed. */
export async function decodePendingPictureV1(file: Blob): Promise<Readonly<{ image: ImageBitmap; width: number; height: number }> | undefined> {
  if (typeof createImageBitmap !== "function" || !file.type.startsWith("image/")) return undefined;
  const stated = statedPictureSizeV1(new Uint8Array(await file.slice(0, HEAD_BYTES).arrayBuffer()));
  if (!stated || !stated.width || !stated.height) return undefined;
  const scale = Math.min(1, PENDING_PICTURE_SIDE_V1 / Math.max(stated.width, stated.height));
  const image = await createImageBitmap(file, { resizeWidth: Math.max(1, Math.round(stated.width * scale)), resizeQuality: "medium" });
  const turned = image.width > image.height !== stated.width > stated.height && image.width !== image.height;
  return { image, width: turned ? stated.height : stated.width, height: turned ? stated.width : stated.height };
}

/** 🚪️ Shows `file` as pending on the surface of `controllerId` at the size an import within `maximumPixels` gives it. The
 * answered `drop` ends it, also while it is still being decoded. */
export function showPendingImportV1({ file, controllerId, maximumPixels, current, cancel }: Readonly<{ file: File; controllerId: string; maximumPixels: number; current: () => boolean; cancel: () => void }>): Readonly<{ drop: () => void; sent: (share: number) => void }> {
  let handle: Readonly<{ drop: () => void; sent: (share: number) => void }> | undefined, dropped = false, share = 0;
  void decodePendingPictureV1(file).then((decoded) => {
    if (!decoded) return;
    if (dropped || !current()) return decoded.image.close();
    handle = pendingPicturesV1.begin({ controllerId, name: file.name, ...fittedPictureSizeV1(decoded.width, decoded.height, maximumPixels), image: decoded.image, current, cancel });
    handle.sent(share);
  }).catch((error: unknown) => console.warn(`[os-shell] no stand-in for ${file.name}`, error));
  return { drop: () => { dropped = true; handle?.drop(); }, sent: (next) => { share = next; handle?.sent(next); } };
}
