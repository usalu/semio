/** 🖼️ The media clipboard port: an app that declares the two hidden `clipboardMedia` arguments on a file import command
 * takes images pasted from the system clipboard through that command, and every copied raster fragment is offered to other
 * applications as a PNG. The system clipboard is only read for a paste a person asked for.
 *
 * @see {@link https://w3c.github.io/clipboard-apis/ Clipboard API and events} */
import type { AppDefinition, Effect } from "@semio-tech/framework";
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { MEDIA_CLIPBOARD_BYTES_ARG, MEDIA_CLIPBOARD_TYPES_ARG, MEDIA_SNIFF_BYTES_V1, groupMediaRoutesV1, mediaFileMaximumBytesV1, mediaPortsV1, routeMediaFileV1, type MediaFileRouteV1, type MediaPortCommandV1, type MediaPortV1 } from "./🧭️route/🟦️.ts";

export { MEDIA_CLIPBOARD_BYTES_ARG, MEDIA_CLIPBOARD_TYPES_ARG, type MediaPortV1 };
/** 🎟️ The paste argument naming the files one native paste event carried. */
export const SYSTEM_MEDIA_ARG = "systemMedia";
export const SYSTEM_PASTE_CHOICE_ARG = "systemPasteChoice";
/** 📍️ The paste argument naming where a dropped file lands, handed on to the import command. */
export const SYSTEM_MEDIA_PLACE_ARG = "systemMediaPlace";

/** 🔎️ The media ports an app declares, in priority order; none for an app that takes text and fragments only. */
export function mediaClipboardPortsV1(app: AppDefinition | undefined): readonly MediaPortV1[] {
  const declared = app as Readonly<{ commands?: readonly MediaPortCommandV1[]; modes?: readonly Readonly<{ commands?: readonly MediaPortCommandV1[] }>[] }> | undefined;
  return mediaPortsV1([...(declared?.commands ?? []), ...(declared?.modes ?? []).flatMap((mode) => mode.commands ?? [])]);
}

/** 🗂️ Every file a native paste or drop carries. */
export function pastedFilesV1(data: Pick<DataTransfer, "items"> | null | undefined): File[] {
  return Array.from(data?.items ?? [])
    .filter((item) => item.kind === "file")
    .flatMap((item) => item.getAsFile() ?? []);
}

const offeredMedia = new Map<number, Readonly<{files: readonly File[]; text?: string}>>();
let offeredMediaToken = 0;
const OFFERED_MEDIA_LIMIT = 4;

/** 🎟️ Holds the files of one paste event under a token, so the paste action stays plain data. */
export function offerPastedMediaV1(files: readonly File[], text?: string): number {
  offeredMedia.set(++offeredMediaToken, { files, ...(text === undefined ? {} : { text }) });
  for (const token of offeredMedia.keys()) if (offeredMedia.size > OFFERED_MEDIA_LIMIT) offeredMedia.delete(token);
  return offeredMediaToken;
}

/** 🎫️ Takes the native contents of one offered paste exactly once. */
export function takeOfferedSystemPasteV1(token: unknown): Readonly<{files: readonly File[]; text?: string}> | undefined {
  if (typeof token !== "number") return undefined;
  const paste = offeredMedia.get(token);
  offeredMedia.delete(token);
  return paste;
}

/** 🗂️ Takes only the files of one offered paste or drop. */
export function takePastedMediaV1(token: unknown): readonly File[] | undefined {
  return takeOfferedSystemPasteV1(token)?.files;
}

/** 📥️ What a captured native paste event carried. A null text marks external HTML that could not be pasted. */
export type CapturedPasteV1 = Readonly<{ text: string | null | undefined; files: readonly File[]; captured: boolean; needsSourceChoice?: true }>;

/** 🧷️ The paste arguments of a captured event: its text, and its files when a port may take them or the person has to be told none does. */
export function systemPasteArgsV1(ports: readonly MediaPortV1[], pasted: CapturedPasteV1): Record<string, unknown> {
  if (pasted.needsSourceChoice) return {
    [SYSTEM_PASTE_CHOICE_ARG]: true,
    [SYSTEM_MEDIA_ARG]: offerPastedMediaV1(pasted.files, typeof pasted.text === "string" ? pasted.text : undefined),
  };
  return {
    ...(pasted.text === undefined ? {} : { systemText: pasted.text }),
    ...(pasted.captured && (ports.length > 0 || pasted.files.length > 0) ? { [SYSTEM_MEDIA_ARG]: offerPastedMediaV1(pasted.files) } : {}),
  };
}

export type RoutedMediaFilesV1 = Readonly<{
  /** 🧺️ The accepted files of each action, in first-seen order. */
  groups: readonly Readonly<{ port: MediaPortV1; files: readonly File[] }>[];
  refused: readonly Readonly<{ file: File; maximumBytes: number }>[];
  unrouted: readonly File[];
}>;

const mediaHeaders = new WeakMap<File, Promise<Uint8Array>>();

const readHeadBytes = async (file: File): Promise<Uint8Array> => {
  const head = file.slice(0, MEDIA_SNIFF_BYTES_V1);
  if (typeof head.arrayBuffer === "function") return new Uint8Array(await head.arrayBuffer());
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(new Uint8Array(reader.result as ArrayBuffer));
    reader.onerror = () => reject(reader.error);
    reader.readAsArrayBuffer(head);
  });
};

function headBytes(file: File): Promise<Uint8Array> {
  const prior = mediaHeaders.get(file);
  if (prior) return prior;
  const reading = readHeadBytes(file).catch(error => {
    mediaHeaders.delete(file);
    throw error;
  });
  mediaHeaders.set(file, reading);
  return reading;
}

/** 🚏️ Routes each file by {@link routeMediaFileV1}; a placed file carries the media type of its content. */
export async function routeMediaFilesV1(ports: readonly MediaPortV1[], files: readonly File[]): Promise<RoutedMediaFilesV1> {
  const routes: MediaFileRouteV1[] = [];
  for (const file of files) routes.push(routeMediaFileV1(ports, { declaredType: file.type, size: file.size, head: ports.length === 0 ? new Uint8Array() : await headBytes(file) }));
  const sorted = groupMediaRoutesV1(routes);
  const typed = (index: number): File => {
    const file = files[index]!, type = routes[index]!.mimeType;
    if (type === file.type) return file;
    const routed = new File([file], file.name, { type, lastModified: file.lastModified });
    const header = mediaHeaders.get(file);
    if (header) mediaHeaders.set(routed, header);
    return routed;
  };
  return {
    groups: sorted.groups.map((group) => ({ port: group.port, files: group.files.map(typed) })),
    refused: sorted.refused.flatMap((index) => {
      const route = routes[index];
      return route?.kind === "too-large" ? [{ file: files[index]!, maximumBytes: mediaFileMaximumBytesV1(route.port, route.mimeType) }] : [];
    }),
    unrouted: sorted.unrouted.map((index) => files[index]!),
  };
}

const preselectedFiles = new WeakMap<object, readonly File[]>();

/** 📂️ The file-open effect that imports pasted or dropped files through the same bounded, chunked, cancellable path as picked ones. */
export function pastedMediaImportEffectV1(port: MediaPortV1, files: readonly File[], args?: Readonly<Record<string, number>>, readAs: "dataUrl" | "text" = "dataUrl"): Effect {
  const effect: Effect = { requestFileOpen: { req: 0, accept: port.mimeTypes.join(","), readAs, importAction: port.action, ...(args === undefined ? {} : { args }), multiple: files.length > 1, maxFileBytes: port.maximumBytes } };
  preselectedFiles.set(effect, files);
  return effect;
}

/** 🔁️ The same file-open effect over files the page already holds. */
export function preselectedEffectV1<Held extends object>(effect: Held, files: readonly File[]): Held {
  const held = { ...effect };
  preselectedFiles.set(held, files);
  return held;
}

/** 🗃️ The files a file-open effect already holds, so no picker opens for it. */
export function preselectedFilesV1(effect: object): readonly File[] | undefined {
  return preselectedFiles.get(effect);
}

export type ClipboardMediaReadV1 =
  | Readonly<{ kind: "read"; text: string | undefined; files: readonly File[] }>
  | Readonly<{ kind: "refused"; reason: "paste-denied" | "paste-unsupported" }>;

/** 🔐️ Reads the system clipboard for a paste a person chose from a menu; the browser may ask for permission. */
export async function readClipboardMediaV1(): Promise<ClipboardMediaReadV1> {
  if (typeof navigator === "undefined" || typeof navigator.clipboard?.read !== "function") return { kind: "refused", reason: "paste-unsupported" };
  try {
    let text: string | undefined;
    const files: File[] = [];
    for (const item of await navigator.clipboard.read()) {
      for (const type of item.types) {
        if (type === "text/plain") text = await (await item.getType(type)).text();
        else if (type.startsWith("image/") || type === "application/pdf") files.push(new File([await item.getType(type)], `clipboard.${type.slice(type.indexOf("/") + 1)}`, { type }));
      }
    }
    return { kind: "read", text, files };
  } catch (error) {
    return { kind: "refused", reason: error instanceof DOMException && error.name === "NotAllowedError" ? "paste-denied" : "paste-unsupported" };
  }
}

const PNG_SIGNATURE = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];

/** 🧬️ The PNG a two-dimensional raster fragment carries, or undefined for every other fragment. */
export function fragmentPngBytesV1(fragment: unknown): Uint8Array<ArrayBuffer> | undefined {
  const { mediaType, packBytes } = (fragment ?? {}) as { mediaType?: { class?: unknown; form?: unknown }; packBytes?: unknown };
  if (mediaType?.class !== "twoD" || mediaType.form !== "raster" || !(Array.isArray(packBytes) || packBytes instanceof Uint8Array)) return undefined;
  if (!PNG_SIGNATURE.every((byte, at) => packBytes[at] === byte)) return undefined;
  return new Uint8Array(packBytes);
}

/** 📤️ Puts a PNG on the system clipboard, with the fragment's text lane beside it so a paste back keeps the richer form. */
export async function writeClipboardImageV1(png: Uint8Array<ArrayBuffer>, text: string | undefined): Promise<"written" | "copy-denied" | "copy-unsupported"> {
  if (typeof navigator === "undefined" || typeof navigator.clipboard?.write !== "function" || typeof ClipboardItem === "undefined") return "copy-unsupported";
  try {
    await navigator.clipboard.write([new ClipboardItem({
      "image/png": new Blob([png], { type: "image/png" }),
      ...(text === undefined || text === "" ? {} : { "text/plain": new Blob([text], { type: "text/plain" }) }),
    })]);
    return "written";
  } catch (error) {
    return error instanceof DOMException && error.name === "NotAllowedError" ? "copy-denied" : "copy-unsupported";
  }
}

export type MediaClipboardNoticeV1 = "copy-denied" | "copy-unsupported" | "paste-denied" | "paste-unsupported" | "paste-type" | "paste-table" | "drop-steps";

const MEDIA_CLIPBOARD_NOTICE_LABELS_V1: Readonly<Record<MediaClipboardNoticeV1, Readonly<{ en: string; de: string }>>> = {
  "copy-denied": { en: "The browser did not allow the image onto the system clipboard. You can still paste it inside semio. Allow clipboard access and copy again.", de: "Der Browser hat das Bild nicht in die Zwischenablage gelassen. Innerhalb von semio lässt es sich weiterhin einfügen. Zugriff auf die Zwischenablage erlauben und erneut kopieren." },
  "copy-unsupported": { en: "This browser cannot put images on the system clipboard. You can still paste it inside semio, or export the image as a file.", de: "Dieser Browser kann keine Bilder in die Zwischenablage legen. Innerhalb von semio lässt es sich weiterhin einfügen, oder das Bild als Datei exportieren." },
  "paste-denied": { en: "The browser did not allow reading the clipboard. Paste with Ctrl+V or Cmd+V, or allow clipboard access.", de: "Der Browser hat das Lesen der Zwischenablage nicht erlaubt. Mit Strg+V oder Cmd+V einfügen oder den Zugriff auf die Zwischenablage erlauben." },
  "paste-unsupported": { en: "This browser cannot read images from the clipboard here. Paste with Ctrl+V or Cmd+V, or import the image as a file.", de: "Dieser Browser kann hier keine Bilder aus der Zwischenablage lesen. Mit Strg+V oder Cmd+V einfügen oder das Bild als Datei importieren." },
  "drop-steps": { en: "Some files are too large to arrive together, so each of those is its own undo step.", de: "Einige Dateien sind zu gross, um gemeinsam anzukommen; jede davon ist ein eigener Rückgängig-Schritt." },
  "paste-type": { en: "This kind of file cannot be inserted here.", de: "Diese Dateiart lässt sich hier nicht einfügen." },
  "paste-table": { en: "This clipboard content could not be pasted. Copy plain text or a smaller table.", de: "Dieser Inhalt der Zwischenablage konnte nicht eingefügt werden. Kopiere reinen Text oder eine kleinere Tabelle." },
};

/** 🗣️ The localized notice; an unknown locale renders every language. */
export function mediaClipboardNoticeTextV1(notice: MediaClipboardNoticeV1, locale: string): string {
  return localizedLabelTextV1(MEDIA_CLIPBOARD_NOTICE_LABELS_V1[notice], locale);
}

/** 🩺️ The code of the notice naming a file above its port's byte limit. */
export const MEDIA_SIZE_REFUSED_CODE_V1 = "shell.mediaClipboard.paste-size";

/** 🩺️ The notice's code, shared by the notice and every probe. */
export function mediaClipboardNoticeCodeV1(notice: MediaClipboardNoticeV1): string {
  return `shell.mediaClipboard.${notice}`;
}
