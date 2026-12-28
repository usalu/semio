import { existsSync } from "node:fs";
import { mkdir, readdir, readFile, writeFile } from "node:fs/promises";
import { homedir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { repositoryCachePartitionRootDataV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import policy from "./🔣️.json" with { type: "json" };

export type NoticeRowV1 = { readonly title: string; readonly file: string };
export type LicenceVerdictV1 = { readonly licences: readonly string[]; readonly copyleft: boolean } | undefined;
export type NoticesV1 = { readonly rows: readonly NoticeRowV1[]; readonly copyleft: readonly string[]; readonly problems: readonly string[] };
type Package = { readonly name: string; readonly version: string; readonly expression: string; readonly directory: string; readonly authors: string; readonly licenceFile?: string };

const TEXT_FILE = /^(?:licen[cs]e|copying|notice|unlicense|copyright)/iu;
const order = (left: string, right: string): number => (left < right ? -1 : left > right ? 1 : 0);

/** ⚖️ The licences one SPDX expression obliges to: of alternatives the first set without copyleft, of conjunctions all; `undefined` when no alternative is made of known identifiers only. */
export function licenceVerdictV1(expression: string, allowed: readonly string[] = policy.allowed, copyleft: readonly string[] = policy.copyleft): LicenceVerdictV1 {
  const tokens = expression.replace(/\//gu, " OR ").match(/\(|\)|[A-Za-z0-9.+-]+/gu) ?? [];
  let at = 0;
  const either = (): string[][] => {
    let found = both();
    while (tokens[at]?.toUpperCase() === "OR") { at++; found = [...found, ...both()]; }
    return found;
  };
  const both = (): string[][] => {
    let found = one();
    while (tokens[at]?.toUpperCase() === "AND") { at++; const next = one(); found = found.flatMap(left => next.map(right => [...left, ...right])); }
    return found;
  };
  const one = (): string[][] => {
    const token = tokens[at++];
    if (token === "(") { const inner = either(); at++; return inner; }
    if (token === undefined) return [["?"]];
    if (tokens[at]?.toUpperCase() === "WITH") { at += 2; return [[`${token} WITH ${tokens[at - 1]}`]]; }
    return [[token]];
  };
  const choices = either();
  if (at < tokens.length || tokens.length === 0) return undefined;
  const known = (set: readonly string[]): boolean => set.every(name => allowed.includes(name) || copyleft.includes(name));
  const free = choices.find(set => set.every(name => allowed.includes(name)));
  if (free) return { licences: free, copyleft: false };
  const bound = choices.find(known);
  return bound ? { licences: bound, copyleft: true } : undefined;
}

/** 🔤️ The copyright and licence lines a TrueType or OpenType font carries in its name table. */
export function fontNoticeV1(bytes: Uint8Array): { readonly copyright: string; readonly licence: string } {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const tables = view.getUint16(4);
  const found: Record<number, string> = {};
  for (let at = 0; at < tables; at++) {
    const record = 12 + at * 16;
    if (String.fromCharCode(...bytes.subarray(record, record + 4)) !== "name") continue;
    const table = view.getUint32(record + 8);
    const strings = table + view.getUint16(table + 4);
    for (let row = 0; row < view.getUint16(table + 2); row++) {
      const entry = table + 6 + row * 12;
      const platform = view.getUint16(entry), id = view.getUint16(entry + 6), length = view.getUint16(entry + 8), offset = strings + view.getUint16(entry + 10);
      if ((id !== 0 && id !== 13) || found[id] !== undefined && platform !== 3) continue;
      const raw = bytes.subarray(offset, offset + length);
      found[id] = new TextDecoder(platform === 1 ? "latin1" : "utf-16be").decode(raw).trim();
    }
  }
  return { copyright: found[0] ?? "", licence: found[13] ?? "" };
}

const toml = (text: string): any => Bun.TOML.parse(text);

/** 🎯️ Whether a `[target.<key>.dependencies]` table is compiled for WebAssembly: the key is evaluated for wasm32 with each declared target system. */
export function wasmTargetV1(key: string, systems: readonly string[] = policy.targetSystems): boolean {
  if (!key.startsWith("cfg(")) return key.startsWith("wasm32");
  const tokens = key.slice(3).match(/\(|\)|,|=|"[^"]*"|[A-Za-z0-9_]+/gu) ?? [];
  return systems.some(system => {
    let at = 0;
    const facts: Record<string, string> = { target_arch: "wasm32", target_family: "wasm", target_os: system, target_pointer_width: "32", target_endian: "little", target_env: system === "wasi" ? "p2" : "" };
    const list = (): boolean[] => { const out: boolean[] = []; at++; while (tokens[at] !== ")" && at < tokens.length) { out.push(term()); if (tokens[at] === ",") at++; } at++; return out; };
    const term = (): boolean => {
      const word = tokens[at++]!;
      if (word === "(") { at--; return list().every(Boolean); }
      if (word === "all") return list().every(Boolean);
      if (word === "any") return list().some(Boolean);
      if (word === "not") return !list()[0];
      if (tokens[at] === "=") { at += 2; return facts[word] === tokens[at - 1]!.slice(1, -1); }
      return false;
    };
    return term();
  });
}

/** 🕸️ The non-development dependency tables a manifest compiles for WebAssembly. */
const compiled = (document: any): any[] => [document, ...Object.entries(document.target ?? {}).filter(([key]) => wasmTargetV1(key)).map(([, table]) => table)];
const read = (path: string): Promise<string> => readFile(path, "utf8");
const home = (path: string, workspace: string): string => (path.startsWith("~/") ? join(homedir(), path.slice(2)) : resolve(workspace, path));

/** 🏠️ Cargo homes used by the current environment and the repository-owned Rust store. */
export function cargoRegistryHomesV1(workspace: string, environment: NodeJS.ProcessEnv = process.env): readonly string[] {
  return [...new Set([environment.CARGO_HOME, join(repositoryCachePartitionRootDataV1(resolve(workspace), "rust"), "cargo", "home"), ...policy.cargoHomes].filter((path): path is string => !!path).map(path => home(path, workspace)))];
}

/** 🗃️ Finds unpacked registry crates in the supplied Cargo homes. */
export async function cargoRegistrySourcesV1(homes: readonly string[]): Promise<Map<string, string>> {
  const found = new Map<string, string>();
  for (const cargo of homes) {
    const source = join(cargo, "registry", "src");
    for (const index of existsSync(source) ? await readdir(source) : []) for (const crate of await readdir(join(source, index))) if (!found.has(crate)) found.set(crate, join(source, index, crate));
  }
  return found;
}

/** 🦀️ The registry crates linked into the named components: the direct dependencies of every workspace crate they build from (never its development dependencies) and, below those, what the locks record. */
export async function rustCratesV1(workspace: string, manifests: readonly string[], closure: (workspace: string, entries: readonly string[]) => { readonly manifests: readonly string[]; readonly absent: readonly { readonly manifest: string }[] }, sources: ReadonlyMap<string, string>): Promise<{ crates: readonly { name: string; version: string }[]; problems: readonly string[] }> {
  const built = closure(workspace, manifests), problems = built.absent.map(row => `missing manifest ${row.manifest}`);
  const local = new Set<string>(), wanted = new Set<string>();
  for (const manifest of built.manifests) {
    const document = toml(await read(join(workspace, manifest)));
    local.add(document.package.name);
    for (const table of compiled(document))
      for (const section of ["dependencies", "build-dependencies"]) for (const [key, value] of Object.entries(table[section] ?? {}) as [string, any][]) if (!value?.path) wanted.add(value?.package ?? key);
  }
  const found = new Map<string, { name: string; version: string }>();
  for (const lock of policy.locks) {
    if (!existsSync(join(workspace, lock))) continue;
    const packages = new Map<string, { name: string; version: string; registry: boolean; needs: readonly string[] }>();
    for (const row of (toml(await read(join(workspace, lock))).package ?? []) as any[]) packages.set(`${row.name} ${row.version}`, { name: row.name, version: row.version, registry: String(row.source ?? "").startsWith("registry+"), needs: row.dependencies ?? [] });
    const todo: string[] = [];
    for (const [, row] of packages) if (local.has(row.name)) for (const need of row.needs) if (wanted.has(need.split(" ")[0]!)) todo.push(need);
    const seen = new Set<string>();
    while (todo.length) {
      const [name, version] = todo.pop()!.split(" ") as [string, string | undefined];
      for (const key of version ? [`${name} ${version}`] : [...packages.keys()].filter(one => packages.get(one)!.name === name)) {
        const row = packages.get(key);
        if (!row?.registry || seen.has(key)) continue;
        seen.add(key);
        found.set(key, row);
        const directory = sources.get(`${row.name}-${row.version}`);
        if (!directory) { todo.push(...row.needs); continue; }
        const linked = new Set<string>();
        for (const table of compiled(toml(await read(join(directory, "Cargo.toml"))))) for (const section of ["dependencies", "build-dependencies"]) for (const [alias, value] of Object.entries(table[section] ?? {}) as [string, any][]) linked.add(value?.package ?? alias);
        todo.push(...row.needs.filter(need => linked.has(need.split(" ")[0]!)));
      }
    }
  }
  return { crates: [...found.keys()].sort(order).map(key => ({ name: found.get(key)!.name, version: found.get(key)!.version })), problems };
}

/** 📦️ The third-party packages a browser bundle of `entries` loads, with the packages those name as dependencies. */
export async function bundledPackagesV1(workspace: string, entries: readonly string[]): Promise<{ directories: readonly string[]; problems: readonly string[] }> {
  const loaded = new Set<string>(), problems: string[] = [];
  const packageOf = (path: string): string | undefined => /^(.*\/node_modules\/(?:@[^/]+\/)?[^/]+)\//u.exec(path.replaceAll("\\", "/"))?.[1];
  for (const entry of entries) {
    const result = await Bun.build({ entrypoints: [resolve(workspace, entry)], target: "browser", throw: false, external: ["virtual:*"], plugins: [{ name: "notices", setup(build) { build.onLoad({ filter: /node_modules\// }, args => { const owner = packageOf(args.path); if (owner) loaded.add(owner); return undefined; }); } }] });
    if (!result.success && !loaded.size) problems.push(`the bundle of ${entry} cannot be resolved`);
  }
  const todo = [...loaded, ...policy.runtimePackages.map(name => join(workspace, "node_modules", name))], found = new Set<string>();
  while (todo.length) {
    const directory = todo.pop()!;
    if (found.has(directory)) continue;
    if (!existsSync(join(directory, "package.json"))) { problems.push(`missing package ${relative(workspace, directory)}`); continue; }
    found.add(directory);
    for (const name of Object.keys(JSON.parse(await read(join(directory, "package.json"))).dependencies ?? {})) {
      let base = directory, next: string | undefined;
      while (!next && base.length >= workspace.length) { const candidate = join(base, "node_modules", name); if (existsSync(candidate)) next = candidate; else base = dirname(base); }
      todo.push(next ?? join(workspace, "node_modules", name));
    }
  }
  return { directories: [...found].sort(order), problems };
}

const MIT = (holders: string): string => `MIT License\n\nCopyright (c) ${holders}\n\nPermission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:\n\nThe above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.\n\nTHE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.\n`;

/** 📝️ The notice of one package: its licence expression and every licence text it ships, or the standard text where it ships none. */
export async function packageNoticeV1(one: Package, apache: string | undefined): Promise<{ text?: string; copyleft: boolean; problem?: string }> {
  const verdict = one.expression ? licenceVerdictV1(one.expression) : undefined;
  if (one.expression && !verdict) return { copyleft: false, problem: `${one.name} ${one.version}: unknown licence "${one.expression}"` };
  const names = (await readdir(one.directory)).filter(name => TEXT_FILE.test(name)).sort(order);
  if (one.licenceFile && !names.includes(one.licenceFile) && existsSync(join(one.directory, one.licenceFile))) names.push(one.licenceFile);
  if (!one.expression && !names.length) return { copyleft: false, problem: `${one.name} ${one.version}: no licence` };
  const texts: string[] = [];
  for (const name of names) { const path = join(one.directory, name); try { texts.push(`---- ${name} ----\n${await read(path)}`); } catch { continue; } }
  if (!texts.length) {
    if (verdict!.licences.includes("Apache-2.0") && apache) texts.push(apache);
    else if (verdict!.licences.includes("MIT")) texts.push(MIT(one.authors || `the ${one.name} authors`));
    else if (verdict!.licences.includes("CC0-1.0")) texts.push("Dedicated to the public domain under CC0 1.0 Universal: https://creativecommons.org/publicdomain/zero/1.0/legalcode\n");
    else return { copyleft: verdict!.copyleft, problem: `${one.name} ${one.version}: ships no text for "${one.expression}"` };
  }
  return { text: `${one.name} ${one.version}\nLicence: ${one.expression || "see the text"}${one.authors ? `\nAuthors: ${one.authors}` : ""}\n\n${texts.join("\n")}`, copyleft: verdict ? verdict.copyleft : true };
}

/** 📜️ Writes every third-party notice of the draw release below `output` and returns the rows of `LICENSES.txt`; `problems` names what is missing or unknown and `copyleft` what obliges more than a notice. */
export async function releaseNoticesV1(workspace: string, output: string, closure: Parameters<typeof rustCratesV1>[2], components: readonly string[], pages: readonly string[], cargoHome?: string): Promise<NoticesV1> {
  await mkdir(output, { recursive: true });
  const rows: NoticeRowV1[] = [], copyleft: string[] = [], problems: string[] = [];
  const add = async (title: string, text: string): Promise<void> => { const file = join(output, `${String(rows.length).padStart(4, "0")}.txt`); await writeFile(file, text); rows.push({ title, file }); };
  const sources = await cargoRegistrySourcesV1(cargoHome === undefined ? cargoRegistryHomesV1(workspace) : [cargoHome]), packages: Package[] = [];
  const rust = await rustCratesV1(workspace, components, closure, sources);
  problems.push(...rust.problems);
  for (const { name, version } of rust.crates) {
    const directory = sources.get(`${name}-${version}`);
    if (!directory) { problems.push(`${name} ${version}: source not in the cargo registry of this machine`); continue; }
    const manifest = toml(await read(join(directory, "Cargo.toml"))).package;
    packages.push({ name, version, expression: manifest.license ?? "", directory, authors: (manifest.authors ?? []).join(", "), ...(manifest["license-file"] ? { licenceFile: manifest["license-file"] } : {}) });
  }
  const bundle = await bundledPackagesV1(workspace, pages);
  problems.push(...bundle.problems);
  for (const directory of bundle.directories) {
    const manifest = JSON.parse(await read(join(directory, "package.json")));
    if (String(manifest.name).startsWith("@semio-tech/")) continue;
    const author = typeof manifest.author === "string" ? manifest.author : manifest.author?.name ?? "";
    packages.push({ name: manifest.name, version: manifest.version, expression: (policy.declaredLicences as Record<string, string>)[manifest.name] ?? (typeof manifest.license === "string" ? manifest.license : manifest.license?.type ?? ""), directory, authors: author });
  }
  let apache: string | undefined;
  for (const one of packages) { const path = join(one.directory, "LICENSE-APACHE"); if (existsSync(path)) { apache = await read(path); break; } }
  for (const one of packages) {
    const notice = await packageNoticeV1(one, apache);
    if (notice.problem) problems.push(notice.problem);
    if (notice.copyleft) copyleft.push(`${one.name} ${one.version}: ${one.expression || "text only"}`);
    if (notice.text) await add(`${one.name} ${one.version}`, notice.text);
  }
  const ofl = existsSync(join(workspace, policy.fontLicenceText)) ? (await read(join(workspace, policy.fontLicenceText))) : "";
  const body = ofl.slice(Math.max(0, ofl.indexOf("SIL OPEN FONT LICENSE Version 1.1")));
  const fonts = new Map<string, Set<string>>();
  for (const root of policy.fontRoots) for (const name of await readdir(join(workspace, root), { recursive: true })) {
    if (!name.endsWith(".ttf")) continue;
    const notice = fontNoticeV1(new Uint8Array(await readFile(join(workspace, root, name))));
    const family = name.split("/")[0]!;
    if (!notice.copyright) problems.push(`font ${name}: no copyright line`);
    else if ((policy.fontFamilies as Record<string, string>)[family] !== "OFL-1.1") problems.push(`font ${name}: no declared licence for the family ${family}`);
    fonts.set(family, (fonts.get(family) ?? new Set()).add(notice.copyright));
  }
  if (!body.startsWith("SIL OPEN FONT LICENSE")) problems.push("the text of the Open Font License is missing");
  for (const [family, holders] of [...fonts].sort()) await add(`Font ${family}`, `${[...holders].filter(Boolean).join("\n")}\n\n${body}`);
  for (const extra of policy.extraNotices) {
    const path = "path" in extra ? join(workspace, extra.path!) : join([...sources].find(([key]) => key.replace(/-\d.*$/u, "") === extra.crate)?.[1] ?? "", extra.file!);
    if (!existsSync(path)) problems.push(`missing notice: ${extra.title}`);
    else await add(extra.title, await read(path));
  }
  return { rows, copyleft: copyleft.sort(order), problems: problems.sort(order) };
}
