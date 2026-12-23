/** 🧩️ Creates a new Flow extension folder from the one template, complete or not at all.
 * @see ./📄️template/🟦️.ts
 * @see ../../🧩️extensions/📖️README.md */
import { existsSync, mkdirSync, mkdtempSync, readdirSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { renderFlowExtensionV1 } from "./📄️template/🟦️.ts";
import texts from "./🔣️.json" with { type: "json" };

export const FLOW_EXTENSIONS_DIRECTORY_V1 = "✏️s/🔌️plugins/🌊️flow/🧩️extensions";

export type FlowExtensionRequestV1 = Readonly<{ name: string; en: string; de: string; icon: string; language: "en" | "de" }>;
export type FlowExtensionPortsV1 = Readonly<{ repoRoot: string; signal?: AbortSignal; report?: (line: string) => void }>;

/** 🚫️ A request that is refused before anything is written; its message is in the requested language. */
export class FlowExtensionRefusalV1 extends Error {
  constructor(readonly code: keyof typeof texts, language: "en" | "de", values: Record<string, string | number> = {}) {
    super(flowExtensionTextV1(language, code, values));
  }
}

/** 🗣️ Says one message of the operation in English or German. */
export function flowExtensionTextV1(language: "en" | "de", code: keyof typeof texts, values: Record<string, string | number> = {}): string {
  return texts[code][language].replace(/\{(\w+)\}/gu, (_, key: string) => String(values[key]));
}

/** 📥️ Reads `<name> --en <title> --de <title> [--icon <emoji>] [--language en|de]`. */
export function parseFlowExtensionRequestV1(segments: readonly string[]): FlowExtensionRequestV1 {
  const options: Record<string, string> = {}, names: string[] = [];
  for (let index = 0; index < segments.length; index++) {
    const segment = segments[index]!;
    if (!segment.startsWith("--")) { names.push(segment); continue; }
    const [key, inline] = segment.slice(2).split(/=(.*)/su) as [string, string?];
    const value = inline ?? segments[++index];
    if (!["en", "de", "icon", "language"].includes(key) || value === undefined || key in options) throw new FlowExtensionRefusalV1("usage", options.language === "de" ? "de" : "en");
    options[key] = value;
  }
  const language = options.language === "de" ? "de" : "en";
  if (names.length !== 1 || options.en === undefined || options.de === undefined || !["en", "de", undefined].includes(options.language)) throw new FlowExtensionRefusalV1("usage", language);
  return Object.freeze({ name: names[0]!, en: options.en, de: options.de, icon: options.icon ?? "🧩️", language });
}

/** 🌱️ Creates the extension folder: validates the request, refuses a taken name, writes into a staging folder and renames it into place, so a failure or a cancellation leaves nothing behind. Returns the folder relative to the repository root. */
export async function createFlowExtensionV1(request: FlowExtensionRequestV1, ports: FlowExtensionPortsV1): Promise<string> {
  const { name, en, de, icon, language } = request, { repoRoot, signal, report = () => {} } = ports;
  if (!/^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$/u.test(name) || name.length > 32) throw new FlowExtensionRefusalV1("name", language, { name });
  for (const title of [en, de]) if (!/^[\p{L}\p{N}](?:[\p{L}\p{N} -]{0,38}[\p{L}\p{N}])?$/u.test(title)) throw new FlowExtensionRefusalV1("title", language, { title });
  if (!/^\p{Extended_Pictographic}[\p{Extended_Pictographic}\p{Emoji_Modifier}\u200d\ufe0f]{0,7}$/u.test(icon)) throw new FlowExtensionRefusalV1("icon", language, { icon });
  const parent = resolve(repoRoot, FLOW_EXTENSIONS_DIRECTORY_V1);
  mkdirSync(parent, { recursive: true });
  const taken = readdirSync(parent, { withFileTypes: true }).find((entry) => entry.isDirectory() && entry.name.replace(/^[^a-z0-9]+/u, "") === name);
  if (taken) throw new FlowExtensionRefusalV1("exists", language, { name, directory: `${FLOW_EXTENSIONS_DIRECTORY_V1}/${taken.name}` });
  const directory = `${FLOW_EXTENSIONS_DIRECTORY_V1}/${icon}${name}`;
  const files = renderFlowExtensionV1({ name, en, de, icon, directory });
  for (const path of files.keys()) if (`${directory}/${path}`.length > 256) throw new FlowExtensionRefusalV1("path", language, { path: `${directory}/${path}` });
  const staging = mkdtempSync(join(parent, ".new-"));
  try {
    let done = 0;
    for (const [path, content] of files) {
      await new Promise((next) => setImmediate(next));
      if (signal?.aborted) throw new FlowExtensionRefusalV1("cancelled", language);
      mkdirSync(dirname(join(staging, path)), { recursive: true });
      writeFileSync(join(staging, path), content, { flag: "wx" });
      report(flowExtensionTextV1(language, "wrote", { done: ++done, total: files.size, path: `${directory}/${path}` }));
    }
    const target = resolve(repoRoot, directory);
    if (existsSync(target)) throw new FlowExtensionRefusalV1("exists", language, { name, directory });
    renameSync(staging, target);
  } finally {
    rmSync(staging, { recursive: true, force: true });
  }
  report(flowExtensionTextV1(language, "created", { directory }));
  return directory;
}
