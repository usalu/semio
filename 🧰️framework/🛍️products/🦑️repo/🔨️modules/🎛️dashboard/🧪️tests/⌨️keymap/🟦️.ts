/** ⌨️ Oracle adapter of the keymap case: Ajv validates the shipped keymap against its schema, Node readline decodes terminal bytes, and an independent spelling reader and keymap builder written from the keymap schema resolve the shared vectors.
 *
 * @see ./🥒️.feature
 * @see https://ajv.js.org/
 * @see https://nodejs.org/api/readline.html#readlineemitkeypresseventsstream-interface
 */
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { PassThrough } from "node:stream";
import { emitKeypressEvents } from "node:readline";

const VECTORS = "shared://⌨️keymap/🔣️.json";
const OWNER = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard";
const SCOPES = ["prefix", "window", "view"] as const;
const MODIFIERS = new Set(["ctrl", "alt", "shift"]);
const KEY_NAMES = new Set(["enter", "esc", "tab", "backtab", "backspace", "delete", "insert", "up", "down", "left", "right", "home", "end", "pageup", "pagedown", "space"]);
const NAMES: Record<string, string> = { return: "enter", escape: "esc", backspace: "backspace", delete: "delete", insert: "insert", up: "up", down: "down", left: "left", right: "right", home: "home", end: "end", pageup: "pageup", pagedown: "pagedown", tab: "tab" };

type Binding = { scope: string; action: string; keys: string[] };
type Keymap = { prefix: string; bindings: Binding[] };
type Pressed = { name?: string; sequence: string; ctrl: boolean; meta: boolean; shift: boolean };
type Vectors = {
  spellings: { spec: string; canonical: string; label: string }[];
  rejected: string[];
  terminal: { bytes: number[]; spec: string }[];
  defaults: { prefix: string; resolve: Probe[] };
  cases: { name: string; prefix: string; overrides: Record<string, string[]>; resolve: Probe[] }[];
};
type Probe = { scope: string; key: string; action: string | null };

/** 📖️ A JSON file of the dashboard owner. */
function owned<T>(ctx: AdapterContext, ...path: string[]): T {
  return JSON.parse(readFileSync(join(ctx.repoRoot, OWNER, ...path), "utf8")) as T;
}

/** 🧫️ The committed vectors. */
function vectors(ctx: AdapterContext): Vectors {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(VECTORS))) as Vectors;
}

/** 🔍️ Reads one spelling of a key into its canonical form; `undefined` names no key. */
function parse(text: string): string | undefined {
  const parts = text.split("+");
  const mods = new Set<string>();
  while (parts.length > 1 && MODIFIERS.has(parts[0]!) && parts.slice(1).join("+") !== "") mods.add(parts.shift()!);
  let key = parts.join("+");
  if (key.length === 0 || (parts.length > 1 && key !== "+")) return undefined;
  if ([...key].length > 1) {
    const fn = /^f(\d+)$/.exec(key);
    if (!KEY_NAMES.has(key) && !(fn && Number(fn[1]) >= 1 && Number(fn[1]) <= 24 && String(Number(fn[1])) === fn[1])) return undefined;
  } else if (/\s/.test(key)) return undefined;
  if (key === "tab" && mods.has("shift")) {
    key = "backtab";
    mods.delete("shift");
  }
  if (key === "backtab") mods.delete("shift");
  if ([...key].length === 1) {
    if (mods.has("shift")) {
      if (mods.has("ctrl") || !/[a-z]/i.test(key)) return undefined;
      key = key.toUpperCase();
      mods.delete("shift");
    }
    if (mods.has("ctrl")) {
      if (!/[a-z]/i.test(key)) return undefined;
      key = key.toLowerCase();
      if ("ijmh".includes(key)) return undefined;
    }
  }
  return `${mods.has("ctrl") ? "ctrl+" : ""}${mods.has("alt") ? "alt+" : ""}${mods.has("shift") ? "shift+" : ""}${key}`;
}

/** 🗣️ The words a person reads for a canonical key: `Ctrl+B`, `Shift+Tab`, `PgUp`, `Space`. */
function label(canonical: string): string {
  const mods: string[] = [];
  let base = canonical;
  for (const mod of ["ctrl", "alt", "shift"]) {
    if (base.startsWith(`${mod}+`) && base.length > mod.length + 1) {
      mods.push(mod);
      base = base.slice(mod.length + 1);
    }
  }
  let shift = mods.includes("shift");
  let text: string;
  if (base === "space") text = "Space";
  else if (base === "backtab") {
    shift = true;
    text = "Tab";
  } else if (base === "pageup") text = "PgUp";
  else if (base === "pagedown") text = "PgDn";
  else if (/^f\d+$/.test(base)) text = base.toUpperCase();
  else if ([...base].length > 1) text = base[0]!.toUpperCase() + base.slice(1);
  else text = mods.includes("ctrl") ? base.toUpperCase() : base;
  return `${mods.includes("ctrl") ? "Ctrl+" : ""}${mods.includes("alt") ? "Alt+" : ""}${shift ? "Shift+" : ""}${text}`;
}

/** 🧲️ The first key two holders of one scope share, the prefix key included. */
function clash(table: ReadonlyMap<string, string[]>, prefix: string): string[] | undefined {
  for (const scope of SCOPES) {
    const holders = new Map<string, string[]>([[prefix, ["prefix"]]]);
    for (const [id, keys] of table) if (id.startsWith(`${scope}.`)) for (const key of keys) holders.set(key, [...(holders.get(key) ?? []), id]);
    const found = [...holders.values()].find((ids) => ids.length > 1);
    if (found) return found;
  }
  return undefined;
}

/** 🧮️ Folds a prefix and per-binding customizations over the defaults; collisions and unusable keys are ignored and counted. */
function build(defaults: Keymap, prefixText: string, overrides: Record<string, string[]>): { prefix: string; table: Map<string, string[]>; problems: number } {
  const table = new Map<string, string[]>(defaults.bindings.map((binding) => [`${binding.scope}.${binding.action}`, binding.keys.map((key) => parse(key)!)]));
  const base = new Map(table);
  let prefix = parse(defaults.prefix)!;
  const changed = new Set<string>();
  let problems = 0;
  const wanted = parse(prefixText);
  const armable = (spec: string | undefined): boolean => spec !== undefined && (/^(shift\+)?([a-z]{2,}\d*|f\d+)$|^(ctrl|alt)\+|\+(ctrl|alt)\+/.test(spec) || spec === "ctrl+space");
  if (wanted === undefined || !armable(wanted)) problems += 1;
  else if (wanted !== prefix) {
    prefix = wanted;
    changed.add("prefix");
  }
  for (const [id, keys] of Object.entries(overrides)) {
    const scope = id.split(".")[0];
    const parsed = keys.map(parse);
    const typing = parsed.some((key) => key !== undefined && scope !== "prefix" && [...key].length === 1);
    if (!table.has(id) || keys.length === 0 || parsed.includes(undefined) || typing || new Set(parsed).size !== parsed.length) {
      problems += 1;
      continue;
    }
    table.set(id, parsed as string[]);
    changed.add(id);
  }
  for (;;) {
    const found = clash(table, prefix);
    if (!found) break;
    const culprits = found.filter((id) => changed.has(id));
    if (culprits.length === 0) break;
    for (const id of culprits) {
      changed.delete(id);
      if (id === "prefix") prefix = parse(defaults.prefix)!;
      else table.set(id, base.get(id)!);
    }
    problems += 1;
  }
  return { prefix, table, problems };
}

/** 🕹️ The action a key triggers in a scope of a built keymap. */
function resolve(built: ReturnType<typeof build>, probe: Probe): string | null {
  const key = parse(probe.key)!;
  if (probe.scope === "prefix" && key === built.prefix) return "send-prefix";
  const hit = [...built.table].find(([id, keys]) => id.startsWith(`${probe.scope}.`) && keys.includes(key));
  return hit === undefined ? null : hit[0].split(".")[1]!;
}

/** 🧩️ What one folded keymap resolves and how many customizations it ignored. */
function folded(defaults: Keymap, prefix: string, overrides: Record<string, string[]>, probes: readonly Probe[]): unknown {
  const built = build(defaults, prefix, overrides);
  return { resolved: probes.map((probe) => resolve(built, probe)), problems: built.problems };
}

/** 📢️ The keys of an action as people read them, the prefix key first in the prefix scope. */
function keysLabel(built: ReturnType<typeof build>, scope: string, action: string): string | null {
  const keys = action === "send-prefix" && scope === "prefix" ? [built.prefix] : built.table.get(`${scope}.${action}`);
  if (keys === undefined) return null;
  const list = keys.map(label).join(" / ");
  return scope === "prefix" ? `${label(built.prefix)} ${list}` : list;
}

/** ⌨️ The keymap spelling of a Node readline key event. */
function spellOut(key: Pressed): string {
  const named = key.name === "tab" && key.shift ? "backtab" : key.name && (NAMES[key.name] ?? (/^f\d+$/.test(key.name) ? key.name : undefined));
  const base = named ?? (key.ctrl ? (key.sequence === "\u0000" ? "space" : key.name!) : key.sequence.slice(-1));
  return `${key.ctrl ? "ctrl+" : ""}${key.meta ? "alt+" : ""}${base}`;
}

/** 📟️ What Node readline decodes of raw terminal bytes. */
async function decoded(bytes: readonly number[]): Promise<string[]> {
  const input = new PassThrough();
  const specs: string[] = [];
  emitKeypressEvents(input);
  input.on("keypress", (_text: string | undefined, key: Pressed) => specs.push(spellOut(key)));
  input.write(Buffer.from(bytes));
  await new Promise((done) => setImmediate(done));
  input.end();
  return specs;
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "key-spellings": {
      oracle: (ctx) => {
        const document = vectors(ctx);
        return {
          projection: {
            spellings: Object.fromEntries(document.spellings.map((row) => [row.spec, { canonical: parse(row.spec), label: label(parse(row.spec)!), roundTrip: parse(parse(row.spec)!) === parse(row.spec) }])),
            rejected: Object.fromEntries(document.rejected.map((text) => [text, parse(text) === undefined])),
          },
        };
      },
    },
    "keymap-is-data": {
      oracle: (ctx) => {
        const keymap = owned<Keymap>(ctx, "⚙️preferences", "⌨️keymap", "🔣️.json");
        const validate = new Ajv({ strict: false }).compile(owned<object>(ctx, "🧬️schema", "⚙️preferences", "⌨️keymap", "🔣️.json"));
        const built = build(keymap, keymap.prefix, {});
        const scopes = Object.fromEntries(SCOPES.map((scope) => [scope, keymap.bindings.filter((binding) => binding.scope === scope).map((binding) => ({ action: binding.action, keys: binding.keys.map((key) => parse(key)) }))]));
        const typing = keymap.bindings.filter((binding) => binding.scope !== "prefix" && binding.keys.some((key) => [...parse(key)!].length === 1)).map((binding) => `${binding.scope}.${binding.action}`);
        const identities = keymap.bindings.map((binding) => `${binding.scope}.${binding.action}`);
        if (validate(keymap) !== true) throw new Error(`the shipped keymap does not match its schema: ${JSON.stringify(validate.errors)}`);
        return { projection: { prefix: parse(keymap.prefix), scopes, conflictFree: clash(built.table, built.prefix) === undefined, actionsOnce: new Set(identities).size === identities.length, typingKeysInDirectScopes: typing } };
      },
    },
    "customizations-fold": {
      oracle: (ctx) => {
        const document = vectors(ctx);
        const defaults = owned<Keymap>(ctx, "⚙️preferences", "⌨️keymap", "🔣️.json");
        const rows: [string, unknown][] = [["defaults", folded(defaults, document.defaults.prefix, {}, document.defaults.resolve)], ...document.cases.map((row): [string, unknown] => [row.name, folded(defaults, row.prefix, row.overrides, row.resolve)])];
        return { projection: Object.fromEntries(rows) };
      },
    },
    "every-action-reachable": {
      oracle: (ctx) => {
        const defaults = owned<Keymap>(ctx, "⚙️preferences", "⌨️keymap", "🔣️.json");
        const built = build(defaults, "ctrl+a", { "prefix.detach": ["n"], "view.back": ["q"], "window.close-window": ["ctrl+q"] });
        const unreachable: string[] = [];
        for (const scope of SCOPES) for (const action of [...defaults.bindings.filter((binding) => binding.scope === scope).map((binding) => binding.action), ...(scope === "prefix" ? ["send-prefix"] : [])]) if (!(keysLabel(built, scope, action) ?? "")) unreachable.push(`${scope}.${action}`);
        return { projection: { unreachable, labels: { "prefix.send-prefix": keysLabel(built, "prefix", "send-prefix"), "prefix.split-right": keysLabel(built, "prefix", "split-right"), "window.close-window": keysLabel(built, "window", "close-window") } } };
      },
    },
    "terminal-bytes": {
      oracle: async (ctx) => {
        const rows = vectors(ctx).terminal;
        return { projection: Object.fromEntries(await Promise.all(rows.map(async (row) => [row.bytes.join(","), await decoded(row.bytes)] as const))) };
      },
    },
  },
});
