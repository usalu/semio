/** ⌨️ Oracle adapter of the controls case: Node readline decodes the terminal bytes of the shared vectors, Ajv validates the shipped keymap and the footer hint vectors against their schemas, and Bun's own string width measures every hint and notice.
 *
 * @see ./🥒️.feature
 * @see https://nodejs.org/api/readline.html#readlineemitkeypresseventsstream-interface
 * @see https://ajv.js.org/
 * @see https://bun.com/docs/api/utils#bun-stringwidth
 */
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { PassThrough } from "node:stream";
import { emitKeypressEvents } from "node:readline";

const CONTROLS = "shared://⌨️controls/🔣️.json";
const FOOTER = "shared://⌨️footer-hints/🔣️.json";
const OWNER = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard";
const NAMES: Record<string, string> = { return: "enter", escape: "esc", backspace: "backspace", delete: "delete", insert: "insert", up: "up", down: "down", left: "left", right: "right", home: "home", end: "end", pageup: "pageup", pagedown: "pagedown", tab: "tab" };

type Pressed = { name?: string; sequence: string; ctrl: boolean; meta: boolean; shift: boolean };
type Hint = { key: string; label: string };
type Footer = { hints: Hint[]; cases: { name: string; width: number; notice: string; kept: number }[] };
type Keymap = { prefix: string; bindings: { scope: string; action: string; keys: string[] }[] };

/** 🧫️ A committed JSON file. */
function committed<T>(ctx: AdapterContext, uri: string): T {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(uri))) as T;
}

/** 📖️ A JSON file of the dashboard owner. */
function owned<T>(ctx: AdapterContext, ...path: string[]): T {
  return JSON.parse(readFileSync(join(ctx.repoRoot, OWNER, ...path), "utf8")) as T;
}

/** 📟️ What Node readline makes of raw terminal bytes. */
async function pressed(bytes: readonly number[]): Promise<Pressed[]> {
  const input = new PassThrough();
  const keys: Pressed[] = [];
  emitKeypressEvents(input);
  input.on("keypress", (_text: string | undefined, key: Pressed) => keys.push(key));
  input.write(Buffer.from(bytes));
  await new Promise((done) => setImmediate(done));
  input.end();
  return keys;
}

/** ⌨️ The keymap spelling of a Node readline key. */
function spellOut(key: Pressed): string {
  const named = key.name === "tab" && key.shift ? "backtab" : key.name && (NAMES[key.name] ?? (/^f\d+$/.test(key.name) ? key.name : undefined));
  const base = named ?? (key.ctrl ? (key.sequence === "\u0000" ? "space" : key.name!) : key.sequence.slice(-1));
  return `${key.ctrl ? "ctrl+" : ""}${key.meta ? "alt+" : ""}${base}`;
}

/** 🔑️ The character a key types and whether Ctrl was held. */
function character(key: Pressed): { key: string; ctrl: boolean } {
  return { key: key.ctrl ? (key.sequence === "\u0000" ? " " : key.name!) : key.sequence, ctrl: key.ctrl };
}

/** 🧮️ The keymap the shipped file holds, validated against its schema. */
function keymap(ctx: AdapterContext): { valid: boolean; keymap: Keymap } {
  const document = owned<Keymap>(ctx, "⚙️preferences", "⌨️keymap", "🔣️.json");
  const validate = new Ajv({ strict: false }).compile(owned<object>(ctx, "🧬️schema", "⚙️preferences", "⌨️keymap", "🔣️.json"));
  return { valid: validate(document) === true, keymap: document };
}

/** 🕹️ The action a key triggers after the prefix. */
function afterPrefix(map: Keymap, key: string): string | null {
  if (key === map.prefix) return "send-prefix";
  return map.bindings.find((binding) => binding.scope === "prefix" && binding.keys.includes(key))?.action ?? null;
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "leader-key-opens-settings": {
      oracle: async (ctx) => {
        const vectors = committed<{ bytes: number[]; events: { key: string; ctrl: boolean }[] }>(ctx, CONTROLS);
        const keys = await pressed(vectors.bytes);
        const specs = keys.map(spellOut);
        const { valid, keymap: map } = keymap(ctx);
        if (!valid) throw new Error("the shipped keymap does not match its schema");
        return { projection: { events: keys.map(character), specs, prefixFirst: specs[0] === map.prefix, afterPrefix: afterPrefix(map, specs[1]!) } };
      },
    },
    "unicode-survives-decoding": {
      oracle: async (ctx) => {
        const keys = (await pressed(committed<{ bytes: number[] }>(ctx, CONTROLS).bytes)).map(character);
        return { projection: { wide: keys.filter((key) => [...key.key].some((char) => char.charCodeAt(0) > 127)) } };
      },
    },
    "notice-takes-room-from-hints": {
      oracle: (ctx) => {
        const fixture = committed<Footer & { version: number }>(ctx, FOOTER);
        const validate = new Ajv({ strict: true }).compile(owned<object>(ctx, "🧬️schema", "⌨️footer-hints", "🔣️.json"));
        if (validate(fixture) !== true) throw new Error(`the footer hint vectors do not match their schema: ${JSON.stringify(validate.errors)}`);
        const kept = (width: number, notice: string): number => {
          const third = Math.floor(width / 3);
          const reserved = Math.min(Math.max(Bun.stringWidth(notice) + 1, third), third * 2);
          let room = width - reserved - 1;
          let count = 0;
          for (const hint of fixture.hints) {
            room -= Bun.stringWidth(hint.key) + Bun.stringWidth(hint.label) + 3;
            if (room < 0) break;
            count += 1;
          }
          return count;
        };
        return {
          projection: {
            wide: fixture.cases.some((row) => Bun.stringWidth(row.notice) !== row.notice.length),
            kept: Object.fromEntries(fixture.cases.map((row) => [row.name, kept(row.width, row.notice)])),
          },
        };
      },
    },
  },
});
