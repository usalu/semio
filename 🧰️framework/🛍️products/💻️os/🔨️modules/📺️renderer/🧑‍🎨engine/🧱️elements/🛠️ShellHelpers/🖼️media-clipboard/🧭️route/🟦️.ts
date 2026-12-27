/** 🧭️ The one rule both renderers share for a pasted or dropped file: which declared media port imports it, decided by the
 * file's content, and where a paste lands. The Rust twin is `🦀️.rs`; `🧪️tests/🧫️fixtures/🔣️.json` binds them.
 *
 * @see {@link https://mimesniff.spec.whatwg.org/ MIME Sniffing Standard} */

export const MEDIA_CLIPBOARD_TYPES_ARG = "clipboardMedia";
export const MEDIA_CLIPBOARD_BYTES_ARG = "clipboardMediaBytes";
/** 👃️ How many leading bytes of a file decide its type. */
export const MEDIA_SNIFF_BYTES_V1 = 4096;
/** 📕️ The PDF header may start anywhere before this offset. */
export const MEDIA_PDF_HEADER_WINDOW_V1 = 1024;
export const SVG_MEDIA_TYPE_V1 = "image/svg+xml";
/** 📷️ The argument whose maximum is the largest picture a command takes with its original kept beside the document. */
export const PICTURE_ORIGINAL_BYTES_ARG = "pictureOriginalBytes";
export const PICTURE_MEDIA_TYPES_V1: readonly string[] = ["image/png", "image/jpeg", "image/gif", "image/webp"];

/** 🔌️ A command that imports media, the types it accepts and its byte limit per file. `maximumCount` is present when one
 * operation takes several files through the paged natural-file route. */
export type MediaPortV1 = Readonly<{ action: string; mimeTypes: readonly string[]; maximumBytes: number; maximumCount?: number; pictureMaximumBytes?: number }>;
/** 📜️ The part of a declared command a media port is read from. */
export type MediaPortCommandV1 = Readonly<{ id: string; args?: readonly Readonly<{ id: string; schema: unknown; default?: unknown }>[] }>;
export type MediaFileRouteV1 =
  | Readonly<{ kind: "import"; mimeType: string; port: MediaPortV1 }>
  | Readonly<{ kind: "too-large"; mimeType: string; port: MediaPortV1 }>
  | Readonly<{ kind: "unrouted"; mimeType: string }>;
export type MediaPointV1 = Readonly<{ x: number; y: number }>;

/** 🔎️ Every media port among the declared commands; declaration order is priority. */
export function mediaPortsV1(commands: readonly MediaPortCommandV1[]): MediaPortV1[] {
  return commands.flatMap((command) => {
    const types = command.args?.find((arg) => arg.id === MEDIA_CLIPBOARD_TYPES_ARG)?.schema as { options?: readonly { value: string }[] } | undefined;
    const bytes = command.args?.find((arg) => arg.id === MEDIA_CLIPBOARD_BYTES_ARG)?.schema as { max?: number } | undefined;
    if (!types?.options?.length || typeof bytes?.max !== "number") return [];
    const declared = new Map((command.args ?? []).map((arg) => [arg.id, arg.default]));
    const count = declared.get("fileMaximumCount");
    const batch = typeof count === "number" && count > 1 && typeof declared.get("fileAccept") === "string" && typeof declared.get("fileMaximumBytes") === "number";
    const picture = (command.args?.find((arg) => arg.id === PICTURE_ORIGINAL_BYTES_ARG)?.schema as { max?: number } | undefined)?.max;
    return [{ action: command.id, mimeTypes: types.options.map((option) => option.value), maximumBytes: bytes.max, ...(batch ? { maximumCount: count } : {}), ...(typeof picture === "number" ? { pictureMaximumBytes: picture } : {}) }];
  });
}

/** 🖋️ Whether the text is an SVG document: an `svg` root after nothing but blanks, declarations and comments. */
export function isSvgMarkupV1(text: string): boolean {
  let at = text.startsWith("\uFEFF") ? 1 : 0;
  const after = (from: number, end: string): number => {
    const found = from < 0 ? -1 : text.indexOf(end, from);
    return found < 0 ? -1 : found + end.length;
  };
  while (at >= 0) {
    while (" \t\r\n\f".includes(text[at] || "x")) at += 1;
    if (text.startsWith("<?", at)) at = after(at + 2, "?>");
    else if (text.startsWith("<!--", at)) at = after(at + 4, "-->");
    else if (text.startsWith("<!", at)) {
      const subset = text.indexOf("[", at);
      const close = text.indexOf(">", at);
      at = after(subset >= 0 && subset < close ? text.indexOf("]", subset) : at, ">");
    } else return /^<(?:svg:)?svg[ \t\r\n\f/>]/.test(text.slice(at, at + 9));
  }
  return false;
}

const SIGNATURES: readonly (readonly [string, readonly (readonly [number, string])[]])[] = [
  ["image/png", [[0, "\x89PNG\r\n\x1a\n"]]],
  ["image/jpeg", [[0, "\xff\xd8\xff"]]],
  ["image/gif", [[0, "GIF87a"]]],
  ["image/gif", [[0, "GIF89a"]]],
  ["image/webp", [[0, "RIFF"], [8, "WEBP"]]],
];

/** 🧬️ The media type the leading bytes show, or undefined for content none of the signatures describes. */
export function mediaContentTypeV1(head: Uint8Array): string | undefined {
  const found = SIGNATURES.find(([, parts]) => parts.every(([offset, magic]) => Array.from(magic).every((character, index) => head[offset + index] === character.charCodeAt(0))));
  if (found) return found[0];
  const text = new TextDecoder().decode(head.subarray(0, MEDIA_SNIFF_BYTES_V1));
  if (isSvgMarkupV1(text)) return SVG_MEDIA_TYPE_V1;
  const header = String.fromCharCode(...head.subarray(0, MEDIA_PDF_HEADER_WINDOW_V1 + 4)).indexOf("%PDF-");
  return header >= 0 && header < MEDIA_PDF_HEADER_WINDOW_V1 ? "application/pdf" : undefined;
}

/** 📏️ Applies the port’s picture limit only to the formats its original-picture path supports. */
export function mediaFileMaximumBytesV1(port: MediaPortV1, mimeType: string): number {
  return (PICTURE_MEDIA_TYPES_V1.includes(mimeType) ? port.pictureMaximumBytes : undefined) ?? port.maximumBytes;
}

/** 🚏️ Where one file goes: its content decides the type, the declared type only when the content is unknown. */
export function routeMediaFileV1(ports: readonly MediaPortV1[], file: Readonly<{ declaredType: string; size: number; head: Uint8Array }>): MediaFileRouteV1 {
  const mimeType = mediaContentTypeV1(file.head) ?? file.declaredType;
  const port = ports.find((entry) => entry.mimeTypes.includes(mimeType));
  if (port === undefined) return { kind: "unrouted", mimeType };
  const limit = mediaFileMaximumBytesV1(port, mimeType);
  return { kind: file.size > limit ? "too-large" : "import", mimeType, port };
}

/** 🧺️ Sorts the routes of several files, in order: the accepted ones by the action that takes them, the refused and the
 * unrouted ones by their position. Each file fails or succeeds on its own. */
export function groupMediaRoutesV1(routes: readonly MediaFileRouteV1[]): Readonly<{ groups: readonly Readonly<{ port: MediaPortV1; files: readonly number[] }>[]; refused: readonly number[]; unrouted: readonly number[] }> {
  const groups: { port: MediaPortV1; files: number[] }[] = [];
  const refused: number[] = [];
  const unrouted: number[] = [];
  routes.forEach((route, index) => {
    if (route.kind === "unrouted") unrouted.push(index);
    else if (route.kind === "too-large") refused.push(index);
    else {
      const group = groups.find((entry) => entry.port.action === route.port.action);
      if (group) group.files.push(index);
      else groups.push({ port: route.port, files: [index] });
    }
  });
  return { groups, refused, unrouted };
}

/** 📝️ Whether a paste follows the clipboard's text instead of its files: the text is still the retained fragment's text
 * lane, there is no file, the text is SVG markup a port takes, or nothing here takes files and there is text or a retained copy. */
export function mediaPasteTakesTextV1(ports: readonly MediaPortV1[], retainedLane: string | undefined, text: string | undefined, fileCount: number, retained = retainedLane !== undefined): boolean {
  const comparable = (value: string): string => value.replace(/\r\n?/g, "\n").replace(/\n$/, "");
  if (fileCount === 0) return true;
  if (ports.length === 0) return text !== undefined || retained;
  if (text === undefined) return false;
  if (retainedLane !== undefined && comparable(text) === comparable(retainedLane)) return true;
  return ports.some((port) => port.mimeTypes.includes(SVG_MEDIA_TYPE_V1)) && isSvgMarkupV1(text);
}

/** 🎯️ The client point a paste lands on: the pointer while it is over the surface, the middle of the view otherwise. */
export function pasteClientPointV1(pointer: MediaPointV1 | undefined, view: Readonly<{ x: number; y: number; width: number; height: number }>): MediaPointV1 {
  const inside = pointer !== undefined && pointer.x >= view.x && pointer.y >= view.y && pointer.x <= view.x + view.width && pointer.y <= view.y + view.height;
  return inside ? pointer : { x: view.x + view.width / 2, y: view.y + view.height / 2 };
}
