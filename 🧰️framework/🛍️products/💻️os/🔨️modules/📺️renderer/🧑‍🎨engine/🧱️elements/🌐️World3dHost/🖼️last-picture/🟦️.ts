/** 🖼️ The last picture of a saved document: what its 3D windows showed, kept on this device and drawn while the same saved bytes are opened again.
 *
 * 🧬️ The stored record is {@link ../🧬️schema/🖼️last-picture/🔣️.json | the last-picture schema}; anything else is ignored, never migrated. */
import { type World3dScene } from "@semio-tech/framework";
import { type WorldParsedCameraState } from "../🔭️scene-schema/🟦️.ts";

export const LAST_PICTURE_FORMAT = 1;
export const LAST_PICTURE_DOCUMENTS = 3;
export const LAST_PICTURE_MAXIMUM_BYTES = 8 * 1024 * 1024;
export const LAST_PICTURE_MAXIMUM_TEXT = 48 * 1024 * 1024;
export const LAST_PICTURE_WINDOWS = 16;
/** 🏷️ The version of the page: the address of the module that writes and reads, which every release changes. */
export const LAST_PICTURE_PAGE: string = import.meta.url;

export const LAST_PICTURE_TEXT_LANES = ["meshesJson", "instancesJson", "selectionJson", "environmentJson", "fitJson", "frameJson", "lodJson", "presentationJson", "chunkingJson", "pointsJson", "referencesJson", "targetVolumesJson", "vorticesJson", "attractionsJson", "terrainJson", "drawingPlanesJson"] as const;
export const LAST_PICTURE_OBJECT_LANES = ["annotations", "scalarField", "modellingOptions"] as const;

export type LastPictureLanesV1 = Partial<Pick<World3dScene, (typeof LAST_PICTURE_TEXT_LANES)[number] | (typeof LAST_PICTURE_OBJECT_LANES)[number]>> & Pick<World3dScene, "meshesJson" | "instancesJson">;
export type LastPictureAreaV1 = Readonly<{ top: number; right: number; bottom: number; left: number }>;
export type LastPictureWindowV1 = Readonly<{ id: string; surfaceId: string; controllerId: string; x: number; y: number; width: number; height: number; camera: WorldParsedCameraState; lanes: LastPictureLanesV1 }>;
export type LastPictureBodyV1 = Readonly<{ area: LastPictureAreaV1; windows: readonly LastPictureWindowV1[]; content: Readonly<Record<string, unknown>> }>;
export type LastPictureRecordV1 = Readonly<{ format: number; page: string; key: string; documentId: string; digest: string; takenAtMs: number; bytes: number; body: Uint8Array }>;
export type LastPictureV1 = Readonly<{ record: LastPictureRecordV1; body: LastPictureBodyV1 }>;

/** 🗄️ Where the records are kept; every operation is one transaction. */
export type LastPictureRecordsV1 = Readonly<{
  read(key: string): Promise<LastPictureRecordV1 | undefined>;
  list(): Promise<readonly Pick<LastPictureRecordV1, "key" | "takenAtMs">[]>;
  write(record: LastPictureRecordV1, drop: readonly string[]): Promise<void>;
  remove(key: string): Promise<void>;
  clear(): Promise<void>;
}>;

export async function lastPictureDigestV1(bytes: Uint8Array): Promise<string> {
  return [...new Uint8Array(await globalThis.crypto.subtle.digest("SHA-256", bytes as BufferSource))].map((byte) => byte.toString(16).padStart(2, "0")).join("");
}

const through = async (bytes: Uint8Array, stream: CompressionStream | DecompressionStream, maximum: number): Promise<Uint8Array> => {
  const chunks: Uint8Array[] = [];
  let length = 0;
  const source = new ReadableStream<Uint8Array>({ start: (controller) => (controller.enqueue(bytes), controller.close()) });
  const reader = source.pipeThrough(stream as ReadableWritablePair<Uint8Array, Uint8Array>).getReader();
  for (let step = await reader.read(); !step.done; step = await reader.read()) {
    length += step.value.byteLength;
    if (length > maximum) {
      await reader.cancel();
      throw new Error("last-picture.too-large");
    }
    chunks.push(step.value);
  }
  const whole = new Uint8Array(length);
  chunks.reduce((at, chunk) => (whole.set(chunk, at), at + chunk.byteLength), 0);
  return whole;
};

const texts = new WeakMap<object, string>();
const textOf = (value: object): string => {
  let text = texts.get(value);
  if (text === undefined) texts.set(value, (text = JSON.stringify(value)));
  return text;
};

/** 🗜️ The compressed body; the text of each mesh is written out once per page and reused. */
export async function encodeLastPictureBodyV1(body: LastPictureBodyV1): Promise<Uint8Array> {
  const content = Object.entries(body.content).map(([reference, mesh]) => `${JSON.stringify(reference)}:${textOf(mesh as object)}`);
  const text = `{"area":${JSON.stringify(body.area)},"windows":${JSON.stringify(body.windows)},"content":{${content.join(",")}}}`;
  if (text.length > LAST_PICTURE_MAXIMUM_TEXT) throw new Error("last-picture.too-large");
  return through(new TextEncoder().encode(text), new CompressionStream("gzip"), LAST_PICTURE_MAXIMUM_BYTES);
}

const object = (value: unknown): value is Record<string, unknown> => typeof value === "object" && value !== null && !Array.isArray(value);
const finite = (value: unknown): value is number => typeof value === "number" && Number.isFinite(value);
const exact = (value: unknown, required: readonly string[], optional: readonly string[] = []): value is Record<string, unknown> =>
  object(value) && required.every((key) => key in value) && Object.keys(value).every((key) => required.includes(key) || optional.includes(key));
const name = (value: unknown): boolean => typeof value === "string" && value.length > 0;
const fraction = (value: unknown): boolean => finite(value) && value >= 0 && value <= 1;
const triple = (value: unknown): boolean => Array.isArray(value) && value.length === 3 && value.every(finite);

const camera = (value: unknown): boolean =>
  object(value) && triple(value.position) && triple(value.target) && (value.up === undefined || triple(value.up)) && finite(value.zoom) && value.zoom > 0 && (value.fov === undefined || finite(value.fov)) && (value.projection === "perspective" || value.projection === "orthographic");

const lanes = (value: unknown): boolean =>
  exact(value, ["meshesJson", "instancesJson"], [...LAST_PICTURE_TEXT_LANES, ...LAST_PICTURE_OBJECT_LANES]) &&
  Object.entries(value).every(([lane, held]) => ((LAST_PICTURE_OBJECT_LANES as readonly string[]).includes(lane) ? object(held) : typeof held === "string"));

const windowRecord = (value: unknown): boolean =>
  exact(value, ["id", "surfaceId", "controllerId", "x", "y", "width", "height", "camera", "lanes"]) &&
  name(value.id) && name(value.surfaceId) && typeof value.controllerId === "string" &&
  [value.x, value.y, value.width, value.height].every(fraction) && camera(value.camera) && lanes(value.lanes);

export function isLastPictureBodyV1(value: unknown): value is LastPictureBodyV1 {
  if (!exact(value, ["area", "windows", "content"])) return false;
  const { area, windows, content } = value;
  return exact(area, ["top", "right", "bottom", "left"]) && Object.values(area).every((inset) => finite(inset) && inset >= 0) &&
    Array.isArray(windows) && windows.length >= 1 && windows.length <= LAST_PICTURE_WINDOWS && windows.every(windowRecord) &&
    object(content) && Object.values(content).every(object);
}

export function isLastPictureHeaderV1(value: unknown): value is LastPictureRecordV1 {
  return exact(value, ["format", "page", "key", "documentId", "digest", "takenAtMs", "bytes", "body"]) &&
    value.format === LAST_PICTURE_FORMAT && name(value.page) && name(value.key) && name(value.documentId) &&
    typeof value.digest === "string" && /^[0-9a-f]{64}$/u.test(value.digest) &&
    Number.isSafeInteger(value.takenAtMs) && (value.takenAtMs as number) >= 0 &&
    value.body instanceof Uint8Array && value.bytes === value.body.byteLength && value.body.byteLength >= 1 && value.body.byteLength <= LAST_PICTURE_MAXIMUM_BYTES;
}

/** 📖️ Reads archive bytes only for a matching picture from this page version. */
export async function readLastPictureV1(records: LastPictureRecordsV1, pointer: LastPicturePointerV1, readSaved: () => Promise<Uint8Array | undefined>, page: string = LAST_PICTURE_PAGE): Promise<LastPictureV1 | null> {
  try {
    const record = await records.read(pointer.key);
    if (!isLastPictureHeaderV1(record) || record.page !== page || record.key !== pointer.key || record.documentId !== pointer.documentId) return null;
    const saved = await readSaved();
    if (saved === undefined || record.digest !== (await lastPictureDigestV1(saved))) return null;
    const body: unknown = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(await through(record.body, new DecompressionStream("gzip"), LAST_PICTURE_MAXIMUM_TEXT)));
    if (!isLastPictureBodyV1(body)) return null;
    const meshes = body.windows.flatMap((held) => JSON.parse(held.lanes.meshesJson) as readonly { readonly content?: string }[]);
    return meshes.every((mesh) => mesh.content === undefined || Object.hasOwn(body.content, mesh.content)) ? { record, body } : null;
  } catch {
    return null;
  }
}

/** ✏️ Keeps one picture and the newest few documents only. */
export async function writeLastPictureV1(records: LastPictureRecordsV1, taken: Readonly<{ key: string; documentId: string; digest: string; takenAtMs: number; body: LastPictureBodyV1; page?: string }>, current?: () => boolean): Promise<number | null> {
  if (current?.() === false) return null;
  const body = await encodeLastPictureBodyV1(taken.body);
  if (current?.() === false) return null;
  const others = (await records.list()).filter((held) => held.key !== taken.key).sort((left, right) => right.takenAtMs - left.takenAtMs);
  if (current?.() === false) return null;
  await records.write(
    { format: LAST_PICTURE_FORMAT, page: taken.page ?? LAST_PICTURE_PAGE, key: taken.key, documentId: taken.documentId, digest: taken.digest, takenAtMs: taken.takenAtMs, bytes: body.byteLength, body },
    others.slice(LAST_PICTURE_DOCUMENTS - 1).map((held) => held.key),
  );
  return body.byteLength;
}

/** 🫙️ Whether the browser's storage runs short: then no picture is kept at all. */
export const lastPictureStorageShortV1 = (estimate: Readonly<{ usage?: number; quota?: number }> | undefined): boolean =>
  estimate?.quota !== undefined && estimate.usage !== undefined && estimate.quota - estimate.usage < Math.max(64 * 1024 * 1024, estimate.quota / 10);

const parsed = <T>(text: string): T | null => {
  try {
    return JSON.parse(text) as T;
  } catch {
    return null;
  }
};

/** 🫥️ The selection lane of a read-only picture: nothing picked, hovered or armed. */
export function lastPictureSelectionJsonV1(selectionJson: string | undefined): string {
  const selection = parsed<Record<string, unknown>>(selectionJson ?? "{}") ?? {};
  return JSON.stringify({ showEdges: selection.showEdges ?? true, shading: selection.shading ?? null, ids: [], selectedIds: [], componentIds: [], targetVolumeIds: [], interactive: false });
}

/** 🫥️ The instances without any picked or hovered mark. */
export function lastPictureInstancesJsonV1(instancesJson: string): string {
  if (!/"(selected|hovered)":true/u.test(instancesJson)) return instancesJson;
  const instances = parsed<readonly Record<string, unknown>[]>(instancesJson);
  return instances === null ? instancesJson : JSON.stringify(instances.map((instance) => ({ ...instance, selected: false, hovered: false })));
}

/** 🧺️ The drawing lanes of one scene and the content they name; `null` while a named mesh is not here. */
export function lastPictureLanesV1(scene: World3dScene): Readonly<{ lanes: LastPictureLanesV1; content: ReadonlyMap<string, unknown> }> | null {
  const meshes = parsed<readonly { readonly content?: string }[]>(scene.meshesJson);
  if (!Array.isArray(meshes)) return null;
  const content = new Map<string, unknown>();
  for (const mesh of meshes) {
    if (mesh.content === undefined) continue;
    const held = scene.meshContent?.get(mesh.content);
    if (!object(held)) return null;
    content.set(mesh.content, held);
  }
  const kept: Record<string, unknown> = {};
  for (const lane of [...LAST_PICTURE_TEXT_LANES, ...LAST_PICTURE_OBJECT_LANES]) if (scene[lane] !== undefined && scene[lane] !== null) kept[lane] = scene[lane];
  return { lanes: { ...kept, meshesJson: scene.meshesJson, instancesJson: lastPictureInstancesJsonV1(scene.instancesJson), selectionJson: lastPictureSelectionJsonV1(scene.selectionJson) }, content };
}

export type LastPictureRectV1 = Readonly<{ left: number; top: number; width: number; height: number }>;

/** 📐️ The canvas insets inside the shell and each window as fractions of the canvas, so another window size keeps the layout. */
export function lastPictureGeometryV1(shell: LastPictureRectV1, area: LastPictureRectV1, windows: readonly LastPictureRectV1[]): Readonly<{ area: LastPictureAreaV1; windows: readonly Readonly<{ x: number; y: number; width: number; height: number }>[] }> | null {
  if (area.width <= 0 || area.height <= 0) return null;
  const inset = (value: number) => Math.max(0, value);
  const part = (value: number) => Math.min(1, Math.max(0, value));
  return {
    area: { top: inset(area.top - shell.top), right: inset(shell.left + shell.width - area.left - area.width), bottom: inset(shell.top + shell.height - area.top - area.height), left: inset(area.left - shell.left) },
    windows: windows.map((held) => ({ x: part((held.left - area.left) / area.width), y: part((held.top - area.top) / area.height), width: part(held.width / area.width), height: part(held.height / area.height) })),
  };
}

const POINTER_KEY = "semio.world3d.picture.next";
export type LastPicturePointerV1 = Readonly<{ key: string; documentId: string }>;
type PointerStorage = Pick<Storage, "getItem" | "setItem" | "removeItem">;

const pointerStorage = (): PointerStorage | null => {
  try {
    return globalThis.localStorage ?? null;
  } catch {
    return null;
  }
};

/** 📌️ Which document the next start of this page is to open. */
export function lastPicturePointerV1(storage: PointerStorage | null = pointerStorage()): LastPicturePointerV1 | null {
  const held = parsed<LastPicturePointerV1>(storage?.getItem(POINTER_KEY) ?? "null");
  return held && name(held.key) && name(held.documentId) ? held : null;
}

export function pointLastPictureV1(pointer: LastPicturePointerV1, storage: PointerStorage | null = pointerStorage()): void {
  try {
    storage?.setItem(POINTER_KEY, JSON.stringify(pointer));
  } catch {
    return;
  }
}

/** 🚮️ The person left this document (new, delete, close): the next start shows no picture of it. */
export function forgetLastPictureV1(documentId: string, storage: PointerStorage | null = pointerStorage()): void {
  if (lastPicturePointerV1(storage)?.documentId === documentId) storage?.removeItem(POINTER_KEY);
}
