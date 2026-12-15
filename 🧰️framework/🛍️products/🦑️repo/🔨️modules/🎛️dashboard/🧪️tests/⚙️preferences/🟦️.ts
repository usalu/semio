/** ⚙️ Oracle adapter of the preferences case: Ajv validates every preference change against the preference schema, an independent journal writer and reader folds the events, and an independent language resolver reads the shared language protocol.
 *
 * @see ./🥒️.feature
 * @see https://ajv.js.org/
 * @see ../../⚙️preferences/🦀️.rs
 */
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import Ajv from "ajv";
import { appendFileSync, existsSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const OWNER = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard";
const PROTOCOL = "🧰️framework/🔨️modules/⚙️runtime/🗣️language/🔣️.json";
const LANGUAGE_VECTORS = "🧰️framework/🔨️modules/⚙️runtime/🗣️language/🧪️tests/🔣️.json";
const PREFERENCES = "shared://⚙️preferences/🔣️.json";
const LANGUAGE_CHOICE = "shared://🌐️language/🔣️.json";
const LIMIT = 1024 * 1024;
const FIELDS = ["language", "appearance", "terminology", "renderer", "layout", "prefix", "bindings"] as const;

type Effective = { language: string | null; appearance: string; terminology: string; renderer: string; layout: string; prefix: string; bindings: Record<string, string[]> };
type Change = Record<string, unknown>;
type Flags = [string, string | null][];

/** 📖️ A JSON file of the repository. */
function repoJson<T>(ctx: AdapterContext, ...path: string[]): T {
  return JSON.parse(readFileSync(join(ctx.repoRoot, ...path), "utf8")) as T;
}

/** 🧫️ A committed vector document. */
function shared<T>(ctx: AdapterContext, uri: string): T {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(uri))) as T;
}

/** 🧬️ The preference schema, the shipped keymap ids and the authored language choices. */
function reference(ctx: AdapterContext) {
  const validate = new Ajv({ strict: false }).compile(repoJson<object>(ctx, OWNER, "🧬️schema", "⚙️preferences", "🔣️.json"));
  const ids = new Set(repoJson<{ bindings: { scope: string; action: string }[] }>(ctx, OWNER, "⚙️preferences", "⌨️keymap", "🔣️.json").bindings.map((row) => `${row.scope}.${row.action}`));
  const choices = repoJson<{ choices: { language: string; name: string }[] }>(ctx, OWNER, "⚙️preferences", "🌐️language", "🔣️.json").choices;
  const typing = (key: string): boolean => !/(^|\+)(ctrl|alt)\+/.test(key) && [...key.replace(/^(shift\+)+/, "")].length === 1;
  const alias = (key: string): boolean => /(^|\+)ctrl\+[ijmh]$/.test(key);
  const valid = (change: unknown): boolean => {
    if (!validate(change)) return false;
    const { prefix, bindings = {} } = change as { prefix?: string; bindings?: Record<string, string[]> };
    return (prefix === undefined || !alias(prefix)) && Object.entries(bindings).every(([id, keys]) => ids.has(id) && !keys.some(alias) && (id.startsWith("prefix.") || !keys.some(typing)));
  };
  return { valid, choices, supported: choices.map((choice) => choice.language) };
}

/** 🧮️ Folds one change over preferences: scalar fields replace, bindings replace per binding. */
function fold(base: Effective, change: Change): Effective {
  const next: Effective = { ...base, bindings: { ...base.bindings } };
  for (const field of FIELDS) {
    if (field === "bindings" || !(field in change)) continue;
    (next as Record<string, unknown>)[field] = change[field];
  }
  for (const [id, keys] of Object.entries((change.bindings ?? {}) as Record<string, string[]>)) next.bindings[id] = keys;
  return next;
}

/** 🏁️ The opinionated defaults the shared vectors state. */
function defaults(ctx: AdapterContext): Effective {
  return shared<{ defaults: Effective }>(ctx, PREFERENCES).defaults;
}

/** 📦️ Preferences in the order the vectors state them, binding ids sorted. */
function shape(value: Effective): Effective {
  return { language: value.language, appearance: value.appearance, terminology: value.terminology, renderer: value.renderer, layout: value.layout, prefix: value.prefix, bindings: Object.fromEntries(Object.entries(value.bindings).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))) };
}

/** 🗣️ Resolves the language by the shared protocol: the explicit variable, the preference list, then the first set locale variable; never a default. */
function resolver(ctx: AdapterContext, supported: string[]) {
  const protocol = repoJson<{ explicitVariable: string; preferenceListVariable: string; preferenceListSeparator: string; environmentOrder: string[]; subtagSeparators: string; neutralTags: string[] }>(ctx, PROTOCOL);
  const separators = new RegExp(`[${[...protocol.subtagSeparators].map((char) => `\\${char}`).join("")}]`);
  const negotiate = (value: string): string | null => {
    const tag = value.trim().toLowerCase().split(separators)[0] ?? "";
    return tag !== "" && !protocol.neutralTags.includes(tag) && supported.includes(tag) ? tag : null;
  };
  return (environment: Record<string, string>): string | null => {
    const explicit = environment[protocol.explicitVariable];
    if (explicit) return negotiate(explicit);
    for (const entry of (environment[protocol.preferenceListVariable] ?? "").split(protocol.preferenceListSeparator)) {
      const found = negotiate(entry);
      if (found) return found;
    }
    const named = protocol.environmentOrder.find((name) => environment[name]);
    return named === undefined ? null : negotiate(environment[named]!);
  };
}

/** 📼️ An event journal written and read by this oracle: one JSON line per change with consecutive revisions, compacted into a snapshot when it would outgrow its limit. */
class Journal {
  private readonly path: string;private readonly valid: (change: unknown) => boolean;
  constructor(path: string, valid: (change: unknown) => boolean) {this.path=path;this.valid=valid;}

  /** 🔎️ Folds the complete lines over the defaults; returns the last revision and whether any event chose a language. */
  read(start: Effective): { preferences: Effective; revision: number; chose: boolean } {
    if (!existsSync(this.path)) return { preferences: start, revision: 0, chose: false };
    let preferences = start;
    let revision = 0;
    let chose = false;
    const text = readFileSync(this.path, "utf8");
    for (const line of text.slice(0, text.lastIndexOf("\n") + 1).split("\n").filter(Boolean)) {
      const event = JSON.parse(line) as { version: number; revision: number; change: Change };
      if (event.version !== 1 || event.revision !== revision + 1 || !this.valid(event.change)) throw new Error("preference events must have consecutive revisions at version 1");
      preferences = fold(preferences, event.change);
      chose ||= "language" in event.change;
      revision = event.revision;
    }
    return { preferences, revision, chose };
  }

  /** 💾️ Publishes one validated change; refuses an invalid one and a cancelled one before touching the file. */
  append(start: Effective, change: Change, cancelled = false): number {
    if (!this.valid(change)) throw new Error("invalid preference change");
    if (cancelled) throw new Error("interrupted");
    mkdirSync(join(this.path, ".."), { recursive: true });
    const { preferences, revision, chose } = this.read(start);
    const line = (number: number, body: Change): string => `${JSON.stringify({ version: 1, revision: number, change: body })}\n`;
    if (existsSync(this.path) ? statSync(this.path).size + line(revision + 1, change).length > LIMIT : false) {
      const snapshot: Change = { ...(chose ? { language: preferences.language } : {}), appearance: preferences.appearance, terminology: preferences.terminology, renderer: preferences.renderer, layout: preferences.layout, prefix: preferences.prefix, ...(Object.keys(preferences.bindings).length > 0 ? { bindings: preferences.bindings } : {}) };
      writeFileSync(this.path, line(1, snapshot) + line(2, change));
      return 2;
    }
    appendFileSync(this.path, line(revision + 1, change));
    return revision + 1;
  }
}

/** 🥇️ Applies explicit command line flags last and strictly. */
function applyFlags(preferences: Effective, flags: Flags, valid: (change: unknown) => boolean): Effective {
  const change: Change = {};
  for (const [name, value] of flags) {
    if (name === "root" || name === "config") {
      if (!value) throw new Error(`--${name} requires a path`);
    } else if (name === "help" || name === "workspace") {
      if (value !== null) throw new Error(`--${name} does not accept a value`);
    } else if (FIELDS.includes(name as (typeof FIELDS)[number])) {
      if (value === null) throw new Error(`--${name} requires a value`);
      change[name] = name === "bindings" ? JSON.parse(value) : value;
    } else throw new Error(`unknown dashboard option --${name}`);
  }
  if (Object.keys(change).length === 0) return preferences;
  if (!valid(change)) throw new Error("invalid preference change");
  return fold(preferences, change);
}

/** 🧪️ Whether a thunk refuses. */
function refuses(work: () => unknown): boolean {
  try {
    work();
    return false;
  } catch {
    return true;
  }
}

/** 🧭️ A fresh scratch directory below the work directory. */
function scratch(ctx: AdapterContext, name: string): string {
  const path = join(ctx.workDir, name);
  rmSync(path, { recursive: true, force: true });
  mkdirSync(path, { recursive: true });
  return path;
}

/** 🗜️ The journal filler that makes a journal almost full: layout events up to the limit. */
function fill(path: string): void {
  let revision = existsSync(path) ? readFileSync(path, "utf8").split("\n").filter(Boolean).length : 0;
  const lines: string[] = [];
  let size = existsSync(path) ? statSync(path).size : 0;
  while (size < LIMIT - 40 && revision <= 40_000) {
    revision += 1;
    const line = `${JSON.stringify({ version: 1, revision, change: { layout: "rows" } })}\n`;
    lines.push(line);
    size += line.length;
  }
  appendFileSync(path, lines.join(""));
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "starting-without-preferences": {
      oracle: (ctx) => {
        const { choices, supported } = reference(ctx);
        const resolve = resolver(ctx, supported);
        const vectors = repoJson<{ resolve: { name: string; args: string[]; environment: Record<string, string>; os: string[] }[] }>(ctx, LANGUAGE_VECTORS).resolve.filter((row) => row.args.length === 0 && row.os.length === 0);
        return { projection: { defaults: shape(defaults(ctx)), system: Object.fromEntries(vectors.map((row) => [row.name, resolve(row.environment)])), choices: choices.map((choice) => choice.name) } };
      },
    },
    "layered-preferences": {
      oracle: (ctx) => {
        const { valid } = reference(ctx);
        const vectors = shared<{ valid: unknown[]; invalid: unknown[]; cases: { layers: Change[] }[] }>(ctx, PREFERENCES);
        const start = defaults(ctx);
        const base = fold(fold(start, { language: "de", renderer: "wgpu-native" }), {});
        const flags: Flags = [["language", "en"], ["layout", "rows"]];
        const mistakes: Flags[] = [[["language", "xx"]], [["unknown", "yes"]], [["root", null]], [["config", ""]], [["workspace", "yes"]]];
        return {
          projection: {
            valid: vectors.valid.map(valid),
            invalid: vectors.invalid.map(valid),
            effective: vectors.cases.map((row) => shape(row.layers.reduce(fold, start))),
            arguments: shape(applyFlags(base, flags, valid)),
            mistakes: mistakes.map((row) => refuses(() => applyFlags(base, row, valid))),
          },
        };
      },
    },
    "customization-survives-reopening": {
      oracle: (ctx) => {
        const { valid } = reference(ctx);
        const start = defaults(ctx);
        const journal = new Journal(join(scratch(ctx, "reopening"), "preferences.jsonl"), valid);
        const writes = Array.from({ length: 8 }, () => journal.append(start, { language: "de", terminology: "reuse" }));
        const replayed = journal.read(start);
        const torn = join(scratch(ctx, "torn"), "preferences.jsonl");
        writeFileSync(torn, `${JSON.stringify({ version: 1, revision: 2, change: { language: "de" } })}\n`);
        const wrongRevision = refuses(() => new Journal(torn, valid).read(start));
        writeFileSync(torn, `${JSON.stringify({ version: 1, revision: 1, change: { language: "de", appearance: null } })}\n`);
        const nullField = refuses(() => new Journal(torn, valid).read(start));
        return { projection: { revisions: writes, replayed: { revision: replayed.revision, preferences: shape(replayed.preferences) }, wrongRevisionRefused: wrongRevision, nullFieldRefused: nullField } };
      },
    },
    "prefix-and-bindings-by-events": {
      oracle: (ctx) => {
        const { valid } = reference(ctx);
        const start = defaults(ctx);
        const root = scratch(ctx, "layers");
        const shared_ = new Journal(join(root, "shared.jsonl"), valid);
        const local = new Journal(join(root, "local.jsonl"), valid);
        shared_.append(start, { prefix: "ctrl+a", bindings: { "prefix.split-right": ["w"], "prefix.detach": ["q"] } });
        local.append(start, { bindings: { "prefix.split-right": ["v"] } });
        const folded = local.read(shared_.read(start).preferences).preferences;
        const holder = (key: string): string | null => Object.entries(folded.bindings).find(([id, keys]) => id.startsWith("prefix.") && keys.includes(key))?.[0]?.split(".")[1] ?? (key === folded.prefix ? "send-prefix" : null);
        const rejected = ['{"prefix":"x"}', '{"prefix":"ctrl+i"}', '{"bindings":{}}', '{"bindings":{"prefix.teleport":["t"]}}', '{"bindings":{"prefix.detach":[]}}', '{"bindings":{"view.back":["q"]}}', '{"bindings":{"prefix.detach":["d","d"]}}', '{"bindings":null}', '{"bindings":{"prefix.detach":"d"}}'];
        const published = new Journal(join(root, "rejected.jsonl"), valid);
        const refused = rejected.map((text) => refuses(() => published.append(start, JSON.parse(text) as Change)));
        const flags: Flags = [["prefix", "alt+x"], ["bindings", '{"prefix.detach":["q"]}']];
        const argumentMistakes: Flags[] = [[["prefix", "x"]], [["bindings", "not-json"]], [["bindings", '{"prefix.nothing":["x"]}']]];
        return {
          projection: {
            prefix: folded.prefix,
            bindings: shape(folded).bindings,
            resolved: { v: holder("v"), q: holder("q"), "ctrl+a": holder("ctrl+a") },
            rejected: refused,
            rejectedPublishedNothing: !existsSync(join(root, "rejected.jsonl")),
            arguments: { prefix: applyFlags(start, flags, valid).prefix, detach: applyFlags(start, flags, valid).bindings["prefix.detach"], mistakes: argumentMistakes.map((row) => refuses(() => applyFlags(start, row, valid))) },
          },
        };
      },
    },
    "language-chain": {
      oracle: (ctx) => {
        const { valid, supported } = reference(ctx);
        const resolve = resolver(ctx, supported);
        const start = defaults(ctx);
        const language = (environment: Record<string, string>, stored: Journal | null): string | null => {
          const override = environment.SEMIO_LANGUAGE;
          if (override !== undefined && !supported.includes(override)) throw new Error("override stays strict");
          return override ?? stored?.read(start).preferences.language ?? resolve(environment);
        };
        const root = scratch(ctx, "chain");
        const stored = new Journal(join(root, "local.jsonl"), valid);
        const system = { LANG: "de_DE.UTF-8" };
        const before = [language(system, null), language({}, null)];
        stored.append(start, { language: "en" });
        const chain = {
          system: before[0],
          unresolved: before[1],
          storedBeatsSystem: language(system, stored),
          overrideBeatsStored: language({ SEMIO_LANGUAGE: "de" }, stored),
          overrideStaysStrict: refuses(() => language({ SEMIO_LANGUAGE: "xx" }, stored)),
        };
        const vectors = shared<{ selection: { actions: string[] }[] }>(ctx, LANGUAGE_CHOICE);
        const choose = (actions: string[]): { outcome: string; language: string | null } => {
          let selected: number | null = null;
          for (const action of actions) {
            if (action === "escape") return { outcome: "cancelled", language: null };
            if (action === "enter" && selected !== null) return { outcome: "accepted", language: supported[selected]! };
            if (action === "1") selected = 0;
            if (action === "2" && supported.length > 1) selected = 1;
            if (action === "up") selected = selected === null ? supported.length - 1 : (selected + supported.length - 1) % supported.length;
            if (action === "down" || action === "tab") selected = selected === null ? 0 : (selected + 1) % supported.length;
          }
          return { outcome: "pending", language: null };
        };
        const cancelled = join(scratch(ctx, "cancelled"), "preferences.jsonl");
        const cancelRefused = refuses(() => new Journal(cancelled, valid).append(start, { language: "de" }, true));
        const compact = (chooses: boolean): unknown => {
          const path = join(scratch(ctx, chooses ? "compact-chosen" : "compact-free"), "preferences.jsonl");
          const journal = new Journal(path, valid);
          journal.append(start, chooses ? { language: "de", prefix: "ctrl+a", bindings: { "prefix.detach": ["q"] } } : { prefix: "ctrl+a", bindings: { "prefix.detach": ["q"] } });
          fill(path);
          const revision = journal.append(start, { appearance: "light" });
          const result = journal.read(start);
          return { revision, replayed: result.revision, language: result.preferences.language, appearance: result.preferences.appearance, layout: result.preferences.layout, prefix: result.preferences.prefix, detach: result.preferences.bindings["prefix.detach"], small: statSync(path).size < 2000 };
        };
        return { projection: { chain, chooser: vectors.selection.map((row) => choose(row.actions)), cancelRefused, cancelPublishedNothing: !existsSync(cancelled), compaction: { free: compact(false), chosen: compact(true) } } };
      },
    },
  },
});
