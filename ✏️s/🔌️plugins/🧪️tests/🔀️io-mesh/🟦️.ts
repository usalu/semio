import { expect, test } from "bun:test";
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import fixture from "./🧫️fixtures/🔣️.json";

type Direction = "import" | "export";
type Row = { readonly import: readonly string[]; readonly export: readonly string[]; readonly na?: Readonly<Record<string, string>> };

const plugins = resolve(import.meta.dir, "../..");
const opaque = new Set(["node_modules", "target", "dist", "🗑️generated", "🤖️generated"]);
const plain = (name: string): string => name.replace(/[^\x20-\x7e]/gu, "");
const walk = (directory: string): string[] => readdirSync(directory, { withFileTypes: true }).flatMap(entry => entry.isDirectory() ? opaque.has(entry.name) ? [] : walk(join(directory, entry.name)) : [join(directory, entry.name)]);
const directories: readonly Direction[] = ["import", "export"];
const targets = fixture.artifacts as Readonly<Record<string, Row>>;

/** 🔗️ Folders of the crates under `🧪️tests` that no crate outside `🧪️tests` depends on, directly or through other crates: what only they mount never reaches production. */
const testOnly = (files: readonly string[]): string[] => {
  const crates = new Map(files.filter(file => file.endsWith("Cargo.toml")).flatMap(file => {
    const text = readFileSync(file, "utf8");
    const name = /^\[package\][^[]*?^name\s*=\s*"([^"]+)"/mu.exec(text)?.[1];
    const needs = text.split(/^(?=\[)/mu).filter(section => /^\[(?:target\..*\.)?dependencies/u.test(section)).flatMap(section => section.match(/[\w-]{4,}/gu) ?? []);
    return name === undefined ? [] : [[name, { folder: `${dirname(file)}${sep}`, needs }] as const];
  }));
  const live = new Set([...crates].filter(([, crate]) => !crate.folder.includes("🧪️tests")).map(([name]) => name));
  for (const name of live) for (const need of crates.get(name)!.needs) if (crates.has(need)) live.add(need);
  return [...crates].filter(([name]) => !live.has(name)).map(([, crate]) => crate.folder);
};

type SharedLeaves = { readonly folder: string; readonly mountedBy: readonly string[] };
const shared = fixture.sharedLeaves as readonly SharedLeaves[];

const sourcesOf = (files: readonly string[]) => files.filter(file => file.endsWith(".rs")).map(file => ({ file, text: readFileSync(file, "utf8") }));
const mountsOf = (sources: readonly { readonly text: string }[]): string[] => sources.flatMap(({ text }) => [...text.matchAll(/#\[path\s*=\s*"([^"]+)"\]/gu)].map(match => match[1]!));

const leavesOf = (direction: Direction, files: readonly string[], mounts: readonly string[]) => files.flatMap(file => {
  const match = new RegExp(`/([^/]*${direction}/[^/]*serializers/[^/]*artifacts/([^/]+)/.*\\.rs)$`, "u").exec(file.replaceAll("\\", "/"));
  return match ? [{ kind: plain(match[2]!), mounted: mounts.some(mount => match[1]!.endsWith(mount) || mount.endsWith(match[1]!)), file: relative(plugins, file) }] : [];
});

const inspect = (artifact: string) => {
  const everything = walk(join(plugins, artifact));
  const unreachable = testOnly(everything);
  const files = everything.filter(file => (!file.includes("🧪️tests") || file.includes("📦️packages")) && !unreachable.some(folder => file.startsWith(folder)));
  const sources = sourcesOf(files);
  const mounts = mountsOf(sources);
  const used = shared.filter(provider => provider.mountedBy.every(marker => sources.some(({ text }) => text.includes(marker))));
  const providers = used.map(provider => walk(join(plugins, provider.folder)).filter(file => !file.includes("🧪️tests")));
  const kinds = (body: string): string[] => [...body.matchAll(/"(?:s\.)?stdio\.([^"]+)"/gu)].map(kind => kind[1]!);
  const constants = new Map(sources.flatMap(({ text }) => [...text.matchAll(/(?:const|static) ([A-Z][A-Z0-9_]*STDIO_KINDS)\s*:[^=]*=\s*&?\[([^\]]*)\]/gu)].map(match => [match[1]!, kinds(match[2]!)] as const)));
  const resolved = (body: string): string[] => [...kinds(body), ...[...body.matchAll(/\b[A-Z][A-Z0-9_]*STDIO_KINDS\b/gu)].flatMap(name => constants.get(name[0]) ?? [])];
  const of = (direction: Direction) => {
    const declared = new Set(sources.flatMap(({ text }) => [...text.matchAll(new RegExp(`fn ${direction}_stdio_kinds\\(\\)[^{]*\\{([^}]*)\\}`, "gu"))].flatMap(match => resolved(match[1]!))));
    const advertised = sources.flatMap(({ file, text }) => [...text.matchAll(new RegExp(`${direction}_stdio_kinds:\\s*([^\\n]+)`, "gu"))].map(match => ({ file: relative(plugins, file), kinds: resolved(match[1]!) })));
    const leaves = [...leavesOf(direction, files, mounts), ...providers.flatMap(provided => leavesOf(direction, provided, mountsOf(sourcesOf(provided))))];
    return { declared, advertised, leaves };
  };
  return { import: of("import"), export: of("export") };
};

test("every plugin artifact has a target row", () => {
  const found = readdirSync(plugins, { withFileTypes: true }).filter(entry => entry.isDirectory() && entry.name !== "🗄️stdio").flatMap(plugin => {
    try {
      return readdirSync(join(plugins, plugin.name, "🗿️artifacts"), { withFileTypes: true }).filter(entry => entry.isDirectory()).map(entry => `${plugin.name}/🗿️artifacts/${entry.name}`);
    } catch {
      return [];
    }
  }).filter(artifact => !fixture.notArtifacts.includes(artifact));
  expect(found.filter(artifact => !(artifact in targets))).toEqual([]);
  expect(Object.keys(targets).filter(artifact => !found.includes(artifact))).toEqual([]);
});

test.each(Object.entries(targets))("%s declares, mounts and implements its target cells", (artifact, row) => {
  const state = inspect(artifact);
  const problems = directories.flatMap(direction => {
    const { declared, advertised, leaves } = state[direction];
    const mounted = new Set(leaves.filter(leaf => leaf.mounted).map(leaf => leaf.kind));
    return [
      ...row[direction].filter(kind => !declared.has(kind)).map(kind => `${direction} ${kind}: not declared`),
      ...row[direction].filter(kind => !mounted.has(kind)).map(kind => `${direction} ${kind}: no mounted leaf`),
      ...[...declared].filter(kind => !row[direction].includes(kind)).map(kind => `${direction} ${kind}: declared without a target`),
      ...advertised.filter(list => list.kinds.toSorted().join() !== [...declared].toSorted().join()).map(list => `${direction}: ${list.file} advertises [${list.kinds.toSorted().join(" ")}]`),
      ...leaves.filter(leaf => !leaf.mounted).map(leaf => `${direction} ${leaf.kind}: unmounted ${leaf.file}`),
    ];
  });
  expect(problems).toEqual([]);
});

test("every exclusion gives a reason and excludes nothing that is a target", () => {
  const wrong = Object.entries(targets).flatMap(([artifact, row]) => Object.entries(row.na ?? {}).filter(([cell, reason]) => {
    const [direction, kind] = cell.split(" ") as [Direction, string];
    return reason.trim().length < 12 || !directories.includes(direction) || row[direction].includes(kind);
  }).map(([cell]) => `${artifact} ${cell}`));
  expect(wrong).toEqual([]);
});
