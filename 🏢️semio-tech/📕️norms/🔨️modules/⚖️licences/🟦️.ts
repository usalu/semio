/** ⚖️ The third-party notices of the published site: npm packages whose modules are in the bundle, registry crates linked into its
 * WebAssembly, and the fonts it holds, each with the licence texts found beside it. Nothing is supplied that is not found.
 * @see https://spdx.github.io/spdx-spec/v2.3/SPDX-license-expressions/ */
import { existsSync, readdirSync, readFileSync, realpathSync, statSync, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { brotliDecompressSync, inflateSync } from "node:zlib";
import { compileJsonSchemaSubset } from "../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };

export type NormsNotice = Readonly<{ group: string; name: string; version: string; licence: string | null; texts: readonly Readonly<{ file: string; text: string }>[]; remark?: string }>;

const LICENCE_FILE = /^(?:licen[cs]e|copying|copyright|notice|unlicense)/iu;
export const NORMS_COPIED_NPM_PACKAGES = ["tailwindcss", "@bytecodealliance/preview2-shim", "@bytecodealliance/jco"] as const;
const validateNpmNotices = compileJsonSchemaSubset(schema.definitions.NpmNotices);
const PERMISSIVE = new Set(["0BSD", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BlueOak-1.0.0", "BSD-2-Clause", "BSD-3-Clause", "CC0-1.0", "CC-BY-4.0", "ISC", "MIT", "MIT-0", "OFL-1.1", "Python-2.0", "Unicode-3.0", "Unicode-DFS-2016", "Unlicense", "Zlib"]);

/** 🚩️ Whether an SPDX expression can be met without a copyleft condition: `permissive`, else `copyleft`, else `unknown`. */
export function normsLicenceClass(expression: string | null): "permissive" | "copyleft" | "unknown" {
  if (!expression) return "unknown";
  const tokens = expression.replaceAll("/", " OR ").match(/\(|\)|[^\s()]+/gu) ?? [];
  let at = 0;
  const atom = (): number => {
    if (tokens[at] === "(") { at += 1; const value = any(); at += 1; return value; }
    let name = tokens[at++] ?? "";
    if (tokens[at] === "WITH") { name += ` WITH ${tokens[at + 1]}`; at += 2; }
    if (PERMISSIVE.has(name)) return 2;
    return /^(?:A?GPL|LGPL|MPL|EPL|CDDL|EUPL|OSL|CC-BY-(?:NC|ND|SA))/u.test(name) ? 1 : 0;
  };
  const all = (): number => { let value = atom(); while (tokens[at] === "AND") { at += 1; value = Math.min(value, atom()); } return value; };
  const any = (): number => { let value = all(); while (tokens[at] === "OR") { at += 1; value = Math.max(value, all()); } return value; };
  return (["unknown", "copyleft", "permissive"] as const)[any()]!;
}

/** 📄️ The licence and notice files lying directly in `directory`. */
function textsIn(directory: string): NormsNotice["texts"] {
  return readdirSync(directory).filter((name) => LICENCE_FILE.test(name) && statSync(join(directory, name)).isFile()).sort().map((file) => ({ file, text: readFileSync(join(directory, file), "utf8") }));
}

/** 📦️ The npm packages of the bundled module ids, plus the packages copied beside the bundle; workspace packages are not third party. */
export function normsNpmNotices(moduleIds: readonly string[], copied: readonly string[] = [], own = "@semio-tech/", options: { strict?: boolean } = {}): readonly NormsNotice[] {
  const roots = new Set(copied);
  for (const id of moduleIds) {
    const match = /^((?:[A-Za-z]:)?\/(?:[^?#]*\/)?node_modules\/(?:@[^/]+\/)?[^/?#]+)/u.exec(id.replaceAll("\\", "/").replace(/^\0+/u, ""));
    if (match) roots.add(match[1]!);
  }
  const found = new Map<string, NormsNotice>();
  for (const root of roots) {
    if (!existsSync(join(root, "package.json"))) {
      if (options.strict) throw Error(`The bundled npm package has no readable manifest: ${root}`);
      continue;
    }
    const directory = realpathSync(root), manifest = JSON.parse(readFileSync(join(directory, "package.json"), "utf8"));
    if (typeof manifest.name === "string" && manifest.name.startsWith(own)) continue;
    if (typeof manifest.name !== "string" || (options.strict && (typeof manifest.version !== "string" || !manifest.version))) {
      if (options.strict) throw Error(`The bundled npm package has no name or version: ${root}`);
      continue;
    }
    const declared = Array.isArray(manifest.licenses) ? manifest.licenses : [manifest.license];
    const licence = typeof manifest.license === "string" ? manifest.license : declared.map((entry: { type?: string } | undefined) => entry?.type).filter(id => typeof id === "string").join(" OR ") || null;
    found.set(`${manifest.name}@${manifest.version}`, { group: "npm", name: manifest.name, version: manifest.version ?? "", licence, texts: textsIn(directory) });
  }
  return [...found.values()];
}

/** 📋️ Reads the scoped bundle's captured npm notices and checks its copied dependencies have attribution. */
export function requireNormsNpmNoticesV1(value: unknown): readonly NormsNotice[] {
  if (validateNpmNotices.validate(value).length) throw Error("Invalid Norms npm notices");
  const { notices } = value as { notices: readonly NormsNotice[] };
  const names = new Set(notices.map(notice => notice.name));
  for (const name of NORMS_COPIED_NPM_PACKAGES) if (!names.has(name)) throw Error(`Norms npm notices are missing ${name}`);
  return notices;
}

type CargoMetadata = Readonly<{
  packages: readonly Readonly<{ id: string; name: string; version: string; license: string | null; source: string | null; manifest_path: string; targets: readonly Readonly<{ kind: readonly string[] }>[] }>[];
  resolve: Readonly<{ nodes: readonly Readonly<{ id: string; deps: readonly Readonly<{ pkg: string; dep_kinds: readonly Readonly<{ kind: string | null }>[] }>[] }>[] }>;
}>;

/** 🦀️ The registry crates reached from `roots` over normal dependencies; build, development and procedural-macro crates are not linked. */
export function normsCrateNotices(metadata: CargoMetadata, roots: readonly string[]): readonly NormsNotice[] {
  const packages = new Map(metadata.packages.map((entry) => [entry.id, entry])), nodes = new Map(metadata.resolve.nodes.map((node) => [node.id, node]));
  const pending = roots.map((name) => {
    const root = metadata.packages.find((entry) => entry.name === name && !entry.source);
    if (!root) throw new Error(`cargo metadata holds no workspace package ${name}`);
    return root.id;
  });
  const seen = new Set<string>(), notices: NormsNotice[] = [];
  while (pending.length) {
    const id = pending.pop()!, entry = packages.get(id)!;
    if (seen.has(id) || entry.targets.some((target) => target.kind.includes("proc-macro"))) continue;
    seen.add(id);
    if (entry.source) notices.push({ group: "Rust", name: entry.name, version: entry.version, licence: entry.license, texts: textsIn(dirname(entry.manifest_path)) });
    for (const dependency of nodes.get(id)!.deps) if (dependency.dep_kinds.some((kind) => kind.kind === null)) pending.push(dependency.pkg);
  }
  return notices;
}

/** 🔤️ The `name` table of a TrueType, OpenType, WOFF or WOFF2 font: copyright (0), family (1), licence (13) and licence address (14). */
export function normsFontNames(bytes: Uint8Array): Readonly<Record<number, string>> {
  const font = Buffer.from(bytes.buffer, bytes.byteOffset, bytes.byteLength), signature = font.toString("latin1", 0, 4);
  let table: Buffer | undefined;
  if (signature === "wOF2") {
    let at = 48, offset = 0, found: [number, number] | undefined;
    const base128 = () => { let value = 0, byte: number; do { byte = font[at++]!; value = value * 128 + (byte & 127); } while (byte & 128); return value; };
    for (let index = 0; index < font.readUInt16BE(12); index += 1) {
      const flags = font[at++]!, tag = flags & 63;
      if (tag === 63) at += 4;
      const original = base128(), version = flags >> 6, transformed = tag === 10 || tag === 11 ? version === 0 : version !== 0;
      const length = transformed ? base128() : original;
      if (tag === 5) found = [offset, length];
      offset += length;
    }
    if (found) table = brotliDecompressSync(font.subarray(at, at + font.readUInt32BE(20))).subarray(found[0], found[0] + found[1]);
  } else {
    const woff = signature === "wOFF", start = woff ? 44 : 12, size = woff ? 20 : 16;
    for (let index = 0; index < font.readUInt16BE(woff ? 12 : 4); index += 1) {
      const row = start + size * index;
      if (font.toString("latin1", row, row + 4) !== "name") continue;
      const offset = font.readUInt32BE(row + (woff ? 4 : 8)), length = font.readUInt32BE(row + (woff ? 8 : 12));
      table = font.subarray(offset, offset + length);
      if (woff && length !== font.readUInt32BE(row + 12)) table = inflateSync(table);
    }
  }
  const names: Record<number, string> = {};
  if (!table) return names;
  const strings = table.readUInt16BE(4);
  for (let index = 0; index < table.readUInt16BE(2); index += 1) {
    const row = 6 + 12 * index, platform = table.readUInt16BE(row), id = table.readUInt16BE(row + 6);
    const length = table.readUInt16BE(row + 8), start = strings + table.readUInt16BE(row + 10);
    if (platform !== 3 || names[id] !== undefined) continue;
    names[id] = Buffer.from(table.subarray(start, start + length)).swap16().toString("utf16le");
  }
  return names;
}

export type NormsFontTexts = Readonly<{ family: RegExp; file: string }>;

/** 🔠️ One notice per font family among `files`; its text is the licence file the repository holds for that family, if it holds one. */
export function normsFontNotices(files: readonly string[], texts: readonly NormsFontTexts[] = [], covered: RegExp = /^KaTeX_/u): readonly NormsNotice[] {
  const found = new Map<string, NormsNotice>();
  for (const file of files) {
    if (covered.test(basename(file))) continue;
    const names = normsFontNames(readFileSync(file)), family = names[1] ?? basename(file);
    const source = texts.find((entry) => entry.family.test(family)), text = source ? readFileSync(source.file, "utf8") : undefined, declared = `${names[13] ?? ""} ${names[14] ?? ""} ${text ?? ""}`;
    const licence = /openfontlicense|scripts\.sil\.org\/OFL|SIL Open Font/iu.test(declared) ? "OFL-1.1" : /apache\.org\/licenses\/LICENSE-2\.0|Apache License/iu.test(declared) ? "Apache-2.0" : null;
    found.set(family, { group: "font", name: family, version: "", licence, texts: source ? [{ file: basename(source.file), text: text! }] : [], ...(names[0] ? { remark: names[0] } : {}) });
  }
  return [...found.values()];
}

const label = (notice: NormsNotice): string => `${notice.name}${notice.version ? ` ${notice.version}` : ""} (${notice.group}, ${notice.licence ?? "no licence id"})${notice.remark ? `: ${notice.remark}` : ""}`;

/** 🧾️ The notices as one text, grouped by identical licence text, then the packages found without one. */
export function normsNoticesText(notices: readonly NormsNotice[]): Readonly<{ text: string; withoutText: readonly string[]; flagged: readonly string[] }> {
  const groups = new Map<string, { text: string; packages: Set<string> }>(), rows = new Map(notices.map((notice) => [`${notice.group} ${notice.name} ${notice.version}`, notice]));
  const sorted = [...rows.entries()].sort(([left], [right]) => (left < right ? -1 : 1)).map(([, notice]) => notice);
  for (const notice of sorted) for (const { text } of notice.texts) {
    const key = text.replace(/\s+/gu, " ").trim();
    const group = groups.get(key) ?? { text: text.replaceAll("\r\n", "\n").trimEnd(), packages: new Set<string>() };
    group.packages.add(label(notice));
    groups.set(key, group);
  }
  const withoutText = sorted.filter((notice) => notice.texts.length === 0).map(label);
  const flagged = sorted.filter((notice) => normsLicenceClass(notice.licence) !== "permissive").map((notice) => `${normsLicenceClass(notice.licence)}: ${label(notice)}`);
  const rule = "=".repeat(78);
  const sections = [...groups.values()].map((group) => `${rule}\n${[...group.packages].join("\n")}\n${"-".repeat(78)}\n${group.text}\n`);
  return { text: [`Third-party notices / Hinweise zu Drittsoftware und Schriften\n${sorted.length} components\n`, ...sections, `${rule}\nwithout a text / ohne Lizenztext (${withoutText.length})\n${"-".repeat(78)}\n${withoutText.join("\n")}\n`].join("\n"), withoutText, flagged };
}

/** 🖨️ Writes `licences.txt` into the published site. */
export function writeNormsNotices(site: string, notices: readonly NormsNotice[]): ReturnType<typeof normsNoticesText> {
  const rendered = normsNoticesText(notices);
  writeFileSync(join(site, "licences.txt"), rendered.text);
  return rendered;
}
