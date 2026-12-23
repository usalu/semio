/** 🩹️ Stand-in for `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🖼️media-clipboard/🧭️route/🟦️.ts`, which no origin had published on 22.12. at 17:00; written from its uses. Delete it when that module arrives. */

/** 📋️ The hidden argument naming the media types an import command takes from the clipboard. */
export const MEDIA_CLIPBOARD_TYPES_ARG = "clipboardMedia";
/** 📏️ The hidden argument naming that command's byte limit per file. */
export const MEDIA_CLIPBOARD_BYTES_ARG = "clipboardMediaBytes";
/** 🖋️ The media type of vector markup. */
export const SVG_MEDIA_TYPE_V1 = "image/svg+xml";
/** 🔬️ How many leading bytes of a file are read to tell its media type. */
export const MEDIA_SNIFF_BYTES_V1 = 4096;

/** 🔌️ One import command that takes media; `maximumCount` marks a command that takes several files at once. */
export type MediaPortV1 = Readonly<{ action: string; mimeTypes: readonly string[]; maximumBytes: number; maximumCount?: number }>;
/** 🧾️ The part of a declared command a media port is read from. */
export type MediaPortCommandV1 = Readonly<{ id: string; args?: readonly Readonly<{ id: string; schema: unknown }>[] }>;
/** 📍️ A client or world point. */
export type MediaPointV1 = Readonly<{ x: number; y: number }>;
/** 🚏️ Where one file goes. */
export type MediaRouteV1 =
  | Readonly<{ kind: "import"; mimeType: string; port: MediaPortV1 }>
  | Readonly<{ kind: "refused"; mimeType: string; port: MediaPortV1 }>
  | Readonly<{ kind: "unrouted"; mimeType: string }>;

/** 🔎️ Every command declaring both arguments, in declaration order. */
export function mediaPortsV1(commands: readonly MediaPortCommandV1[]): readonly MediaPortV1[] {
  return commands.flatMap((command) => {
    const types = command.args?.find((arg) => arg.id === MEDIA_CLIPBOARD_TYPES_ARG)?.schema as { options?: readonly { value: string }[] } | undefined;
    const bytes = command.args?.find((arg) => arg.id === MEDIA_CLIPBOARD_BYTES_ARG)?.schema as { max?: number } | undefined;
    return types?.options?.length && typeof bytes?.max === "number" ? [{ action: command.id, mimeTypes: types.options.map((option) => option.value), maximumBytes: bytes.max }] : [];
  });
}

const SIGNATURES: readonly (readonly [string, readonly (readonly [number, string])[]])[] = [
  ["image/png", [[0, "\x89PNG\r\n\x1a\n"]]],
  ["image/jpeg", [[0, "\xff\xd8\xff"]]],
  ["image/gif", [[0, "GIF87a"]]],
  ["image/gif", [[0, "GIF89a"]]],
  ["image/webp", [[0, "RIFF"], [8, "WEBP"]]],
  ["image/bmp", [[0, "BM"]]],
  ["image/tiff", [[0, "II*\0"]]],
  ["image/tiff", [[0, "MM\0*"]]],
  ["application/pdf", [[0, "%PDF-"]]],
];

const isSvgText = (text: string): boolean => /^\uFEFF?\s*</.test(text) && /<(?:svg:)?svg[\s>/]/.test(text);

const sniffedType = (head: Uint8Array): string | undefined =>
  SIGNATURES.find(([, parts]) => parts.every(([offset, magic]) => Array.from(magic).every((character, at) => head[offset + at] === character.charCodeAt(0))))?.[0]
  ?? (isSvgText(new TextDecoder().decode(head)) ? SVG_MEDIA_TYPE_V1 : undefined);

/** 🧭️ The first port listing the media type of the file's content, or of its declared type when the content is unknown. */
export function routeMediaFileV1(ports: readonly MediaPortV1[], file: Readonly<{ declaredType: string; size: number; head: Uint8Array }>): MediaRouteV1 {
  const mimeType = sniffedType(file.head) ?? file.declaredType.toLowerCase();
  const port = ports.find((candidate) => candidate.mimeTypes.includes(mimeType));
  if (port === undefined) return { kind: "unrouted", mimeType };
  return { kind: file.size > port.maximumBytes ? "refused" : "import", mimeType, port };
}

/** 🧺️ The accepted files of each port in first-seen order, split at its count limit, with the refused and unrouted ones by index. */
export function groupMediaRoutesV1(routes: readonly MediaRouteV1[]): Readonly<{ groups: readonly Readonly<{ port: MediaPortV1; files: readonly number[] }>[]; refused: readonly number[]; unrouted: readonly number[] }> {
  const groups: { port: MediaPortV1; files: number[] }[] = [];
  const refused: number[] = [];
  const unrouted: number[] = [];
  routes.forEach((route, index) => {
    if (route.kind === "unrouted") return void unrouted.push(index);
    if (route.kind === "refused") return void refused.push(index);
    const open = groups.find((group) => group.port === route.port && group.files.length < (route.port.maximumCount ?? Infinity));
    if (open) open.files.push(index);
    else groups.push({ port: route.port, files: [index] });
  });
  return { groups, refused, unrouted };
}

/** 🧷️ Whether a paste carrying files follows the text route: the text is still the retained fragment's text lane, there is no file, vector
 * markup arrives as text for a port that takes it, or an app without a port has a text or a retained fragment to paste. */
export function mediaPasteTakesTextV1(ports: readonly MediaPortV1[], retainedLane: string | undefined, text: string | undefined, fileCount: number, retained: boolean): boolean {
  const comparable = (value: string): string => value.replace(/\r\n?/g, "\n").replace(/\n$/, "");
  if (fileCount === 0) return true;
  if (retainedLane !== undefined && text !== undefined && comparable(text) === comparable(retainedLane)) return true;
  if (ports.length === 0) return text !== undefined || retained;
  return text !== undefined && isSvgText(text) && ports.some((port) => port.mimeTypes.includes(SVG_MEDIA_TYPE_V1));
}

/** 🎯️ Where a paste lands on a surface: at the pointer while it is over it, else at its middle. */
export function pasteClientPointV1(pointer: MediaPointV1 | undefined, box: Readonly<{ x: number; y: number; width: number; height: number }>): MediaPointV1 {
  const inside = pointer !== undefined && pointer.x >= box.x && pointer.x <= box.x + box.width && pointer.y >= box.y && pointer.y <= box.y + box.height;
  return inside ? pointer : { x: box.x + box.width / 2, y: box.y + box.height / 2 };
}
