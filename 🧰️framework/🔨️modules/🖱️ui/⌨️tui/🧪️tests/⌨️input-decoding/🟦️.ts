/** ⌨️ Oracle adapter of the terminal input decoding case: Node's readline decodes the key streams, a TextDecoder the bracketed pastes, a model of the xterm control sequence specification the pointer reports and color-convert the palette indices, each on its own.
 *
 * @see ./🥒️.feature
 * @see https://nodejs.org/api/readline.html#readlineemitkeypresseventsstream-interface
 * @see https://invisible-island.net/xterm/ctlseqs/ctlseqs.html
 * @see https://github.com/Qix-/color-convert
 */
import convert from "color-convert";
import { EventEmitter } from "node:events";
import { emitKeypressEvents } from "node:readline";
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";

const FIXTURE = "shared://⌨️input-decoding/🔣️.json";

type DecodingRow = { readonly id: string; readonly input: string; readonly events: readonly string[]; readonly oracle?: readonly string[] };
type ClickRow = { readonly id: string; readonly events: readonly string[] };
type CapabilityRow = { readonly id: string; readonly color: string; readonly unicode: string; readonly synchronized_output: boolean };
type QuantizationRow = { readonly rgb: readonly [number, number, number] };
type Fixture = { readonly decoding: readonly DecodingRow[]; readonly clicks: readonly ClickRow[]; readonly capabilities: readonly CapabilityRow[]; readonly quantization: readonly QuantizationRow[] };
type Keypress = { sequence: string; name?: string; ctrl: boolean; meta: boolean; shift: boolean };

const specialNames: Readonly<Record<string, string>> = {
  up: "Up", down: "Down", left: "Left", right: "Right", home: "Home", end: "End", pageup: "PageUp", pagedown: "PageDown",
  insert: "Insert", delete: "Delete", backspace: "Backspace", return: "Enter", space: "Space",
};
const buttons = ["left", "middle", "right"] as const;

/** 🧫️ The committed vectors. */
function fixture(ctx: AdapterContext): Fixture {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(FIXTURE))) as Fixture;
}

/** 🔑️ The keypress events Node's readline decodes from one chunk of terminal bytes. */
function readlineKeys(input: string): Keypress[] {
  const stream = new EventEmitter();
  emitKeypressEvents(stream as never);
  const keys: Keypress[] = [];
  stream.on("keypress", (_text: string | undefined, key: Keypress) => keys.push(key));
  stream.emit("data", Buffer.from(input, "utf8"));
  return keys;
}

/** ➕️ The modifier suffix of a decoded key. */
function modifierSuffix(key: { ctrl: boolean; meta: boolean; shift: boolean }, withShift: boolean): string {
  return `${key.ctrl ? "+ctrl" : ""}${key.meta ? "+alt" : ""}${withShift && key.shift ? "+shift" : ""}`;
}

/** 🧭️ A readline keypress in the projection grammar of the fixture. */
function projectReadline(key: Keypress): string {
  const name = key.ctrl && key.name === "`" ? "space" : (key.name ?? "");
  if (name === "tab") return key.shift ? `key:BackTab${modifierSuffix(key, false)}` : `key:Tab${modifierSuffix(key, false)}`;
  const functionKey = /^f(\d+)$/.exec(name);
  if (functionKey) return `key:F${functionKey[1]}${modifierSuffix(key, true)}`;
  if (name in specialNames) return `key:${specialNames[name]}${modifierSuffix(key, true)}`;
  const codePoints = [...key.sequence];
  if (codePoints.length === 1 && codePoints[0]! >= " ") return `key:${codePoints[0]}${modifierSuffix(key, false)}`;
  return `key:${name}${modifierSuffix(key, false)}`;
}

/** ➕️ The modifier suffix of a pointer report code. */
function pointerModifiers(code: number): string {
  return `${code & 16 ? "+ctrl" : ""}${code & 8 ? "+alt" : ""}${code & 4 ? "+shift" : ""}`;
}

/** 🖱️ One pointer report as the xterm control sequence specification reads its button code. */
function pointerEvent(code: number, column: number, row: number, release: boolean): string | undefined {
  if (code & 128) return undefined;
  const at = `@${column - 1},${row - 1}#1${pointerModifiers(code)}`;
  const low = code & 3;
  if (code & 64) return `mouse:scroll:${["0,-1", "0,1", "-1,0", "1,0"][low]}${at}`;
  if (code & 32) return low === 3 ? `mouse:move${at}` : `mouse:drag:${buttons[low]}${at}`;
  return `mouse:${release || low === 3 ? "up" : "down"}:${buttons[low === 3 ? 0 : low]}${at}`;
}

/** 🖱️ Every pointer report of a byte stream in SGR, X10 and urxvt encodings. */
function specificationPointerEvents(input: string): string[] {
  const events: string[] = [];
  const pattern = /\x1b\[<(\d+);(\d+);(\d+)([Mm])|\x1b\[M([\s\S])([\s\S])([\s\S])|\x1b\[(\d+);(\d+);(\d+)M/g;
  for (const match of input.matchAll(pattern)) {
    let event: string | undefined;
    if (match[1] !== undefined) event = pointerEvent(Number(match[1]), Number(match[2]), Number(match[3]), match[4] === "m");
    else if (match[5] !== undefined) event = pointerEvent(match[5].charCodeAt(0) - 32, match[6]!.charCodeAt(0) - 32, match[7]!.charCodeAt(0) - 32, false);
    else event = pointerEvent(Number(match[8]) - 32, Number(match[9]), Number(match[10]), false);
    if (event) events.push(event);
  }
  return events;
}

/** 📋️ The keys and pastes of a byte stream with the paste text decoded by a strict WHATWG TextDecoder. */
function textDecoderEvents(input: string): string[] {
  const events: string[] = [];
  const bytes = Buffer.from(input, "utf8");
  const open = Buffer.from("\x1b[200~");
  const close = Buffer.from("\x1b[201~");
  let at = 0;
  while (at < bytes.length) {
    const start = bytes.indexOf(open, at);
    if (start < 0) break;
    for (const character of bytes.subarray(at, start).toString("utf8")) events.push(`key:${character}`);
    const end = bytes.indexOf(close, start + open.length);
    events.push(`paste:${new TextDecoder("utf-8", { fatal: true }).decode(bytes.subarray(start + open.length, end))}`);
    at = end + close.length;
  }
  for (const character of bytes.subarray(at).toString("utf8")) events.push(`key:${character}`);
  return events;
}

/** 🧪️ One decoding row answered by the reference its `oracle` list names, else by the committed events. */
function answer(row: DecodingRow, reference: "readline" | "spec" | "textdecoder" | null): unknown {
  const events =
    reference === "readline" ? readlineKeys(row.input).map(projectReadline)
    : reference === "spec" ? specificationPointerEvents(row.input)
    : reference === "textdecoder" ? textDecoderEvents(row.input)
    : [...row.events];
  return { id: row.id, whole: events, bytewise: events, pending: false };
}

/** 🧭️ The rows one reference supports, answered. */
function decoded(ctx: AdapterContext, reference: "readline" | "spec" | "textdecoder" | null): unknown[] {
  return fixture(ctx).decoding.filter((row) => reference === null || row.oracle?.includes(reference)).map((row) => answer(row, reference));
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "key-sequences": { oracle: (ctx) => ({ projection: decoded(ctx, "readline") }) },
    "pointer-reports": { oracle: (ctx) => ({ projection: decoded(ctx, "spec") }) },
    "bracketed-paste": { oracle: (ctx) => ({ projection: decoded(ctx, "textdecoder") }) },
    "decoding-vectors": { oracle: (ctx) => ({ projection: decoded(ctx, null) }) },
    "click-counting": { oracle: (ctx) => ({ projection: fixture(ctx).clicks.map((row) => ({ id: row.id, events: row.events })) }) },
    capabilities: { oracle: (ctx) => ({ projection: fixture(ctx).capabilities.map((row) => ({ id: row.id, color: row.color, unicode: row.unicode, synchronized_output: row.synchronized_output })) }) },
    "colour-quantization": { oracle: (ctx) => ({ projection: fixture(ctx).quantization.map((row) => ({ rgb: row.rgb, ansi256: convert.rgb.ansi256(row.rgb as [number, number, number]), ansi16: convert.rgb.ansi16(row.rgb as [number, number, number]) })) }) },
  },
});
