/** 🔗️ Launch links: a document travels compressed in the URL fragment, which no server receives, and is read as untrusted input.
 * `#[anchor&]open=1.<base64url(deflate-raw(envelope))>[&p.<key>=<value>]*`
 * @see https://developer.mozilla.org/en-US/docs/Web/API/Compression_Streams_API */
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";

/** 🏷️ The clipboard fragment schema that asks the shell to copy a link to this page. */
export const LAUNCH_LINK_SCHEMA = "semio.launch-link/v1";
/** 🚪️ The one action a link may reach; a program accepts links by declaring it. */
export const LAUNCH_ACTION_ID = "openSharedLink";
export const LAUNCH_LINK_MAXIMUM_CHARS = 32_000;
export const LAUNCH_ENVELOPE_MAXIMUM_BYTES = 120_000;
const PARAMETER_PREFIX = "p.";
const PARAMETER_MAXIMUM_COUNT = 64;
const VERSION = "1.";

export type LaunchEnvelope = Readonly<{ payload: string; mode?: string }>;
export type LaunchRefusal = "too-large" | "malformed";
export type LaunchLinkWritten = Readonly<{ kind: "link"; url: string }> | Readonly<{ kind: "refused"; reason: LaunchRefusal; size: number; limit: number }>;
export type LaunchLinkRead =
  | Readonly<{ kind: "none" }>
  | Readonly<{ kind: "launch"; envelope: LaunchEnvelope; parameters: Readonly<Record<string, string>> }>
  | Readonly<{ kind: "refused"; reason: LaunchRefusal }>;

/** 🧾️ Accepts exactly the envelope shape; anything else is `undefined`. */
export function parseLaunchEnvelope(text: string): LaunchEnvelope | undefined {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return undefined;
  }
  if (value === null || typeof value !== "object" || Array.isArray(value)) return undefined;
  const { payload, mode, ...rest } = value as Record<string, unknown>;
  if (Object.keys(rest).length > 0 || typeof payload !== "string") return undefined;
  if (mode !== undefined && (typeof mode !== "string" || !/^[a-z][a-zA-Z0-9-]{0,63}$/.test(mode))) return undefined;
  return mode === undefined ? { payload } : { payload, mode };
}

async function transformed(bytes: Uint8Array, stream: CompressionStream | DecompressionStream, limit: number): Promise<Uint8Array | "too-large"> {
  const writer = stream.writable.getWriter();
  void writer.write(bytes as BufferSource).catch(() => undefined);
  void writer.close().catch(() => undefined);
  const reader = stream.readable.getReader();
  const chunks: Uint8Array[] = [];
  let size = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    size += value.length;
    if (size > limit) {
      void reader.cancel().catch(() => undefined);
      return "too-large";
    }
    chunks.push(value);
  }
  const joined = new Uint8Array(size);
  let at = 0;
  for (const chunk of chunks) {
    joined.set(chunk, at);
    at += chunk.length;
  }
  return joined;
}

const base64Url = (bytes: Uint8Array): string => {
  let binary = "";
  for (const byte of bytes) binary += String.fromCharCode(byte);
  return btoa(binary).replaceAll("+", "-").replaceAll("/", "_").replace(/=+$/, "");
};

const fromBase64Url = (text: string): Uint8Array | undefined => {
  if (!/^[A-Za-z0-9_-]*$/.test(text) || text.length % 4 === 1) return undefined;
  return Uint8Array.from(atob(text.replaceAll("-", "+").replaceAll("_", "/")), (char) => char.charCodeAt(0));
};

const parts = (hash: string): string[] => hash.replace(/^#/, "").split("&").filter((part) => part !== "");
const isLaunchPart = (part: string): boolean => part.startsWith("open=") || part.startsWith(PARAMETER_PREFIX);

export type LaunchPage = Readonly<{ origin: string; pathname: string; search?: string; hash: string }>;

/** 🎯️ The query parameters that choose the host's plugin and app role, with the values each may carry. */
const HOST_PARAMETERS = { plugin: /^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/, role: /^(viewer|editor)$/ } as const;

/** 🧭️ The query of a link to `search`'s page: what selects the host or app, never anything else. */
export function launchLinkQuery(search: string): string {
  const current = new URLSearchParams(search);
  const kept = Object.entries(HOST_PARAMETERS).flatMap(([name, shape]) => {
    const value = current.get(name);
    return value !== null && shape.test(value) ? [[name, value]] : [];
  });
  return kept.length === 0 ? "" : `?${new URLSearchParams(kept).toString()}`;
}

/** ✍️ The link to `page` carrying `envelope`; other parts of the current fragment stay, the query keeps only {@link launchLinkQuery}. */
export async function writeLaunchLink(page: LaunchPage, envelope: LaunchEnvelope): Promise<LaunchLinkWritten> {
  const bytes = new TextEncoder().encode(JSON.stringify(envelope));
  if (bytes.length > LAUNCH_ENVELOPE_MAXIMUM_BYTES) return { kind: "refused", reason: "too-large", size: bytes.length, limit: LAUNCH_ENVELOPE_MAXIMUM_BYTES };
  const compressed = (await transformed(bytes, new CompressionStream("deflate-raw"), Number.MAX_SAFE_INTEGER)) as Uint8Array;
  const fragment = [...parts(page.hash).filter((part) => !isLaunchPart(part)), `open=${VERSION}${base64Url(compressed)}`].join("&");
  const url = `${page.origin}${page.pathname}${launchLinkQuery(page.search ?? "")}#${fragment}`;
  return url.length > LAUNCH_LINK_MAXIMUM_CHARS ? { kind: "refused", reason: "too-large", size: url.length, limit: LAUNCH_LINK_MAXIMUM_CHARS } : { kind: "link", url };
}

/** 📖️ Reads a location fragment: bounded before and during decompression, strictly UTF-8, exact envelope shape. */
export async function readLaunchLink(hash: string): Promise<LaunchLinkRead> {
  if (hash.length > LAUNCH_LINK_MAXIMUM_CHARS) return parts(hash.slice(0, LAUNCH_LINK_MAXIMUM_CHARS)).some((part) => part.startsWith("open=")) ? { kind: "refused", reason: "too-large" } : { kind: "none" };
  const all = parts(hash);
  const open = all.find((part) => part.startsWith("open="));
  if (open === undefined) return { kind: "none" };
  const malformed = { kind: "refused", reason: "malformed" } as const;
  const encoded = open.slice("open=".length);
  const compressed = encoded.startsWith(VERSION) ? fromBase64Url(encoded.slice(VERSION.length)) : undefined;
  if (compressed === undefined) return malformed;
  try {
    const bytes = await transformed(compressed, new DecompressionStream("deflate-raw"), LAUNCH_ENVELOPE_MAXIMUM_BYTES);
    if (bytes === "too-large") return { kind: "refused", reason: "too-large" };
    const envelope = parseLaunchEnvelope(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
    if (envelope === undefined) return malformed;
    const parameters = new Map<string, string>();
    for (const part of all.filter((candidate) => candidate.startsWith(PARAMETER_PREFIX)).slice(0, PARAMETER_MAXIMUM_COUNT)) {
      const at = part.indexOf("=");
      if (at > PARAMETER_PREFIX.length) parameters.set(decodeURIComponent(part.slice(PARAMETER_PREFIX.length, at)), decodeURIComponent(part.slice(at + 1)));
    }
    return { kind: "launch", envelope, parameters: Object.fromEntries(parameters) };
  } catch {
    return malformed;
  }
}

const NOTICES = {
  en: {
    copied: "Link copied. The whole document is inside the link; nothing was uploaded.",
    "too-large": "This document is too large for a link. Download it as a file and send the file instead.",
    malformed: "This link is damaged or incomplete and was not opened.",
    opened: "Opened the document from the link. Undo restores what was here before.",
    failed: "The document could not be opened. Try opening the link again.",
    blocked: "The browser refused to copy. Try again from the button.",
    unsupported: "This app cannot open links.",
  },
  de: {
    copied: "Link kopiert. Das ganze Dokument steckt im Link; nichts wurde hochgeladen.",
    "too-large": "Dieses Dokument ist zu groß für einen Link. Laden Sie es als Datei herunter und senden Sie die Datei.",
    malformed: "Dieser Link ist beschädigt oder unvollständig und wurde nicht geöffnet.",
    opened: "Dokument aus dem Link geöffnet. Rückgängig stellt den vorherigen Stand wieder her.",
    failed: "Das Dokument konnte nicht geöffnet werden. Öffnen Sie den Link erneut.",
    blocked: "Der Browser hat das Kopieren verweigert. Versuchen Sie es erneut über die Schaltfläche.",
    unsupported: "Diese App kann keine Links öffnen.",
  },
} as const;

/** 💬️ The notice text of one link outcome in the shell's language. */
export function launchLinkNotice(notice: keyof (typeof NOTICES)["en"], locale: string): string {
  return localizedLabelTextV1({ en: NOTICES.en[notice], de: NOTICES.de[notice] }, locale);
}

export type LaunchCopyPorts = Readonly<{
  page: LaunchPage;
  write: (text: string) => Promise<boolean>;
  notify: (notice: keyof (typeof NOTICES)["en"], kind: "info" | "warning") => void;
}>;

/** 📋️ Serves a clipboard effect that asks for a link; `false` leaves any other fragment to the ordinary clipboard. */
export function copyLaunchLink(fragment: unknown, ports: LaunchCopyPorts): boolean {
  if (fragment === null || typeof fragment !== "object") return false;
  const { schema, dslText } = fragment as { schema?: unknown; dslText?: unknown };
  if (schema !== LAUNCH_LINK_SCHEMA) return false;
  const envelope = typeof dslText === "string" ? parseLaunchEnvelope(dslText) : undefined;
  if (envelope === undefined) {
    ports.notify("malformed", "warning");
    return true;
  }
  void writeLaunchLink(ports.page, envelope).then(async (written) => {
    if (written.kind === "refused") ports.notify(written.reason, "warning");
    else if (await ports.write(written.url)) ports.notify("copied", "info");
    else ports.notify("blocked", "warning");
  });
  return true;
}
