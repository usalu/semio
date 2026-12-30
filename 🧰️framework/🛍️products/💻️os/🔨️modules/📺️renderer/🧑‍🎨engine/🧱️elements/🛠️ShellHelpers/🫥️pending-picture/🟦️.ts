/** 🫥️ Pictures a person picked that are still on their way into a document. A surface shows each where and as large as it will
 * arrive, clearly as not imported yet, until the real layer is there, the import ends or another document is shown. Nothing of
 * it is part of the document: it is never saved, exported or edited.
 *
 * @see {@link https://html.spec.whatwg.org/multipage/imagebitmap-and-animations.html#dom-createimagebitmap createImageBitmap} */
import { readStatedPictureSizeV1 } from "../📐️picture-limit/📄️header/🟦️.ts";
import { drawPictureOrientationV1, readWebpOrientationV1 } from "../📷️picture-import/🧭️webp-orientation/🟦️.ts";

/** 🖼️ The longest side of the decoded stand-in; the surface stretches it to the size the picture arrives at. */
export const PENDING_PICTURE_SIDE_V1 = 1024;

export type PendingPictureV1 = Readonly<{ id: number; owner: string; name: string; preview?: string; width: number; height: number; image: ImageBitmap | null; cancel: () => void; sent?: number }>;

/** ⏱️ The least time between two redraws of a transfer share. */
export const PENDING_PROGRESS_MILLISECONDS = 100;

type Entry = Omit<PendingPictureV1, "sent"> & { sent?: number; told?: number; progressTimer?: ReturnType<typeof setTimeout>; readonly current: () => boolean; documentId?: string };

/** 🗂️ Binds transfers to the displayed document. Only the transfer knows when its own operation settles. */
export function createPendingPicturesV1() {
  const entries: Entry[] = [];
  const documents = new Map<string, { id: string }>();
  const listeners = new Map<string, Set<() => void>>();
  const versions = new Map<string, number>();
  let version = 0, next = 0;
  const displayed = (entry: Entry) => entry.documentId === documents.get(entry.owner)?.id;
  const changed = (owner: string) => {
    if (entries.some(entry => entry.owner === owner)) versions.set(owner, ++version);
    else versions.delete(owner);
    listeners.get(owner)?.forEach(listener => listener());
  };
  const publishProgress = (entry: Entry, now: number) => {
    clearTimeout(entry.progressTimer);
    delete entry.progressTimer;
    entry.told = now;
    changed(entry.owner);
  };
  const drop = (id: number) => {
    const at = entries.findIndex(entry => entry.id === id);
    if (at < 0) return;
    const entry = entries.splice(at, 1)[0]!;
    clearTimeout(entry.progressTimer);
    entry.image?.close();
    changed(entry.owner);
  };
  return {
    version: (owner: string) => versions.get(owner) ?? 0,
    subscribe(owner: string, listener: () => void) {
      const group = listeners.get(owner) ?? new Set<() => void>();
      listeners.set(owner, group);
      group.add(listener);
      return () => {
        group.delete(listener);
        if (!group.size) listeners.delete(owner);
      };
    },
    visible: (owner: string) => entries.filter(entry => entry.owner === owner && displayed(entry)),
    begin(picture: Omit<PendingPictureV1, "id" | "cancel"> & Readonly<{ current: () => boolean; cancel: () => void }>) {
      const id = ++next;
      entries.push({ ...picture, id, documentId: documents.get(picture.owner)?.id, cancel: () => {
        const entry = entries.find(candidate => candidate.id === id);
        if (!entry || !displayed(entry)) return;
        drop(id);
        if (picture.current()) picture.cancel();
      } });
      changed(picture.owner);
      return { id, current: () => picture.current() && entries.some(entry => entry.id === id && displayed(entry)), drop: () => drop(id), attach(image: ImageBitmap, width: number, height: number) {
        const index = entries.findIndex(entry => entry.id === id);
        const entry = entries[index];
        if (!entry || !entry.current()) {
          image.close();
          drop(id);
          return;
        }
        if (!displayed(entry)) { image.close(); return; }
        entry.image?.close();
        entries[index] = { ...entry, image, width, height };
        changed(picture.owner);
      }, sent: (share: number) => {
        const entry = entries.find((candidate) => candidate.id === id);
        if (!entry) return;
        if (!entry.current()) return drop(id);
        if (!Number.isFinite(share) || (entry.sent ?? 0) >= Math.min(1, share)) return;
        entry.sent = Math.min(1, share);
        const now = performance.now();
        const delay = entry.told === undefined ? 0 : PENDING_PROGRESS_MILLISECONDS - (now - entry.told);
        if (entry.sent === 1 || delay <= 0) {
          publishProgress(entry, now);
          return;
        }
        entry.progressTimer ??= setTimeout(() => {
          const pending = entries.find(candidate => candidate.id === id);
          if (!pending) return;
          if (!pending.current()) return drop(id);
          publishProgress(pending, performance.now());
        }, Math.ceil(delay));
      } };
    },
    see(owner: string, documentId: string) {
      const document = { id: documentId };
      documents.set(owner, document);
      let bound = false;
      for (const entry of [...entries]) {
        if (entry.owner !== owner) continue;
        if (!entry.current()) drop(entry.id);
        else if (entry.documentId === undefined) {
          entry.documentId = documentId;
          bound = true;
        }
      }
      if (bound || entries.some(entry => entry.owner === owner)) changed(owner);
      return () => {
        if (documents.get(owner) !== document) return;
        documents.delete(owner);
        if (entries.some(entry => entry.owner === owner)) changed(owner);
      };
    },
    shown(owner: string, documentId: string): readonly PendingPictureV1[] {
      return entries.filter((entry) => entry.owner === owner && entry.documentId === documentId);
    },
  };
}

/** 🎞️ The stand-in of `file` through the browser's own scaled decode, with the size its pixels have as displayed. */
export async function decodePendingPictureV1(file: Blob, current: () => boolean): Promise<Readonly<{ image: ImageBitmap; width: number; height: number }> | undefined> {
  if (!current() || typeof createImageBitmap !== "function") return undefined;
  let webp = false, media = file.type;
  const neutral = media === "" || media === "application/octet-stream";
  if (media === "image/webp" || neutral) {
    const head = new Uint8Array(await file.slice(0, 12).arrayBuffer());
    if (!current()) return undefined;
    webp = head.length >= 12 && head[0] === 82 && head[1] === 73 && head[2] === 70 && head[3] === 70 && head[8] === 87 && head[9] === 69 && head[10] === 66 && head[11] === 80;
    if (neutral) {
      if (webp) media = "image/webp";
      else if (head.length >= 8 && [137, 80, 78, 71, 13, 10, 26, 10].every((value, index) => head[index] === value)) media = "image/png";
      else if (head.length >= 3 && head[0] === 255 && head[1] === 216 && head[2] === 255) media = "image/jpeg";
    }
  }
  if (!webp && !media.startsWith("image/")) return undefined;
  const stated = await readStatedPictureSizeV1(file);
  if (!current() || !stated || !stated.width || !stated.height) return undefined;
  const longest = Math.max(stated.width, stated.height), shortest = Math.min(stated.width, stated.height);
  if (longest > shortest * PENDING_PICTURE_SIDE_V1) return undefined;
  if (!webp) {
    const width = Math.min(shortest, Math.floor(PENDING_PICTURE_SIDE_V1 * shortest / longest));
    const image = await createImageBitmap(media === file.type ? file : new Blob([file], { type: media }), { resizeWidth: width, resizeQuality: "medium" });
    if (!current()) { image.close(); return undefined; }
    const turned = image.width > image.height !== stated.width > stated.height && image.width !== image.height;
    return { image, width: turned ? stated.height : stated.width, height: turned ? stated.width : stated.height };
  }
  const orientation = await readWebpOrientationV1(file);
  if (!current()) return undefined;
  const width = Math.min(stated.width, Math.floor(PENDING_PICTURE_SIDE_V1 * stated.width / longest));
  const image = await createImageBitmap(file.type === "image/webp" ? file : new Blob([file], { type: "image/webp" }), { resizeWidth: width, resizeQuality: "medium", imageOrientation: "none" });
  if (!current() || image.width < 1 || image.height < 1 || image.width > PENDING_PICTURE_SIDE_V1 || image.height > PENDING_PICTURE_SIDE_V1) { image.close(); return undefined; }
  const displayedWidth = orientation >= 5 ? stated.height : stated.width, displayedHeight = orientation >= 5 ? stated.width : stated.height;
  if (orientation === 1) return { image, width: displayedWidth, height: displayedHeight };
  let canvas: OffscreenCanvas | HTMLCanvasElement | undefined;
  try {
    const canvasWidth = orientation >= 5 ? image.height : image.width, canvasHeight = orientation >= 5 ? image.width : image.height;
    if (typeof OffscreenCanvas === "function") canvas = new OffscreenCanvas(canvasWidth, canvasHeight);
    else if (typeof document !== "undefined") { canvas = document.createElement("canvas"); canvas.width = canvasWidth; canvas.height = canvasHeight; }
    if (!canvas) return undefined;
    const context = canvas.getContext("2d");
    if (!context) return undefined;
    drawPictureOrientationV1(context as OffscreenCanvasRenderingContext2D, image, canvasWidth, canvasHeight, orientation);
    if (!current()) return undefined;
    const oriented = "transferToImageBitmap" in canvas ? canvas.transferToImageBitmap() : await createImageBitmap(canvas);
    if (!current()) { oriented.close(); return undefined; }
    return { image: oriented, width: displayedWidth, height: displayedHeight };
  } finally {
    image.close();
    if (canvas) { canvas.width = 0; canvas.height = 0; }
  }
}
