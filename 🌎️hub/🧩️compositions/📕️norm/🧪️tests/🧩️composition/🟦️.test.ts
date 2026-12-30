/** 📕️ The authored norm owner roster agrees with its schema, the artifact identities, the component crates and the app folders. */
import { expect, test } from "bun:test";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import Ajv from "ajv";
import schema from "../../🧩️composition/🧬️schema/🔣️.json" with { type: "json" };
import roster from "../../🧩️composition/🔣️.json" with { type: "json" };

const root = resolve(import.meta.dir, "../../../../..");
const composition = "🧩️compositions/📕️norm";
const artifacts = join(root, "✏️s/🔌️plugins/📕️norm/🗿️artifacts");
const json = (path: string) => JSON.parse(readFileSync(path, "utf8"));
const toml = (path: string) => Bun.TOML.parse(readFileSync(path, "utf8")) as any;
const componentCrate = (owner: (typeof roster.owners)[number]) => `${composition}/${owner.root}/🧩️component/📦️packages/🦀️rust`;
const families = new Map(
  readdirSync(artifacts)
    .filter(folder => existsSync(join(artifacts, folder, "📜️artifact-definition.json")))
    .map(folder => {
      const definition = json(join(artifacts, folder, "📜️artifact-definition.json")) as { id: string; artifact: string };
      return [definition.artifact, { folder, id: definition.id }] as const;
    }),
);

test("the roster satisfies its schema", () => {
  const validate = new Ajv({ allErrors: true, strict: true }).compile(schema);
  expect(validate(roster), JSON.stringify(validate.errors)).toBe(true);
  expect(validate({ ...roster, owners: [{ ...roster.owners[0], id: "norm" }] })).toBe(false);
  expect(new Set(roster.owners.map(owner => owner.id)).size).toBe(roster.owners.length);
  expect(new Set(roster.owners.map(owner => owner.root)).size).toBe(roster.owners.length);
});

test("every artifact family has exactly one owner that names its identity", () => {
  expect(roster.owners.flatMap(owner => owner.families).sort()).toEqual([...families.keys()].sort());
  for (const owner of roster.owners) for (const family of owner.families) expect(families.get(family)?.id).toBe(`s.${owner.id}.${family}`);
});

test("every owner ships a component crate with a playground per family as a hub member", () => {
  const members = new Set<string>(toml(join(root, "🌎️hub/Cargo.toml")).workspace.members);
  for (const owner of roster.owners) {
    const crate = componentCrate(owner);
    const manifest = toml(join(root, "🌎️hub", crate, "Cargo.toml"));
    expect(manifest.package.metadata.component.package).toBe(`semio:${owner.id}`);
    expect(manifest.package.metadata.semio.playground.map((entry: { variant: string }) => entry.variant).sort()).toEqual([...owner.families].sort());
    expect(members.has(crate), crate).toBe(true);
  }
});

test("the repo build registry resolves exactly the six authored Norm component crates", () => {
  type BuildOwner = { name: string; manifest: string };
  const expected = roster.owners.map(owner => {
    const manifest = `🌎️hub/${componentCrate(owner)}/Cargo.toml`;
    return [toml(join(root, manifest)).package.name as string, manifest];
  });
  const prefix = `🌎️hub/${composition}/`;
  const registered = (json(join(root, "📋️build-owners.json")).owners as BuildOwner[])
    .filter(owner => owner.manifest.startsWith(prefix) && owner.name.endsWith("-component"))
    .map(owner => [owner.name, owner.manifest]);
  expect(registered.sort()).toEqual(expected.sort());
});

test("each Norm component's locked build closure is independent of every sibling component", () => {
  type LockedPackage = { name: string; version: string; source?: string; dependencies?: string[] };
  const packages = toml(join(root, "🌎️hub/Cargo.lock")).package as LockedPackage[];
  const components = roster.owners.map(owner => toml(join(root, "🌎️hub", componentCrate(owner), "Cargo.toml")).package.name as string);
  const key = (item: LockedPackage) => `${item.name} ${item.version}${item.source ? ` (${item.source})` : ""}`;
  const references = new Map<string, LockedPackage>();
  for (const [name, named] of Map.groupBy(packages, item => item.name)) {
    if (named.length === 1) references.set(name, named[0]!);
    for (const [version, versioned] of Map.groupBy(named, item => item.version)) {
      if (versioned.length === 1) references.set(`${name} ${version}`, versioned[0]!);
      for (const item of versioned) references.set(key(item), item);
    }
  }
  const graphlib = require("graphlib") as typeof import("graphlib");
  const graph = new graphlib.Graph();
  for (const item of packages) {
    graph.setNode(key(item));
    for (const reference of item.dependencies ?? []) {
      const target = references.get(reference);
      if (!target) throw Error(`Unresolved locked dependency ${reference} from ${key(item)}`);
      graph.setEdge(key(item), key(target));
    }
  }
  const selected = new Set(components.map(name => {
    const item = references.get(name);
    if (!item) throw Error(`Missing unique locked Norm component ${name}`);
    return key(item);
  }));
  expect(selected.size).toBe(roster.owners.length);
  for (const component of selected) expect(graphlib.alg.preorder(graph, [component]).filter(item => selected.has(item))).toEqual([component]);
});

test("every family has editor and viewer apps under its owner", () => {
  for (const owner of roster.owners) for (const family of owner.families) for (const role of ["✏️editor", "👁️viewer"]) {
    const app = join(root, "🌎️hub", composition, owner.root, "🗃️apps", families.get(family)!.folder, role, "📦️packages/🦀️rust/Cargo.toml");
    expect(existsSync(app), app).toBe(true);
  }
});
