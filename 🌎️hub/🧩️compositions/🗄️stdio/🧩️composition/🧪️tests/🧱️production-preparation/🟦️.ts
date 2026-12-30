import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync, existsSync, rmSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import * as toml from "@iarna/toml";
import Ajv from "ajv";
import cases from "../🧫️fixtures/🧱️production-preparation/🔣️.json";
import mounted from "../🧫️fixtures/🧱️production-preparation/mounted-apps.json";
import ownerSchema from "../../🧬️schema/🔣️.json";
import { runStdioPreparationV1 } from "../../🛠️prepare/🟦️.ts";
import { BRIDGE_MANIFEST, CATALOG_MANIFEST, COMPONENT_MANIFEST, prepareStdioCatalogDefinition, prepareStdioComposition, readStdioCompositionInputs } from "../../🟦️.ts";

const root = resolve(import.meta.dir, "../../../../../..");
const owner = join(root, "🌎️hub/🧩️compositions/🗄️stdio");
type PackagePartition = { root: string; enum: string; variants: string[]; appLibraries?: PackagePartition[] };
type CompositionOwner = { id: string; root: string; enum: string; main: boolean; shards: PackagePartition[]; appLibraries?: PackagePartition[] };

function compositionOwners(): CompositionOwner[] {
  return JSON.parse(readFileSync(join(owner, "🧩️composition/🔣️.json"), "utf8")).owners;
}

test("base guest retains only local runtime artifact dependencies", () => {
  const manifest = readFileSync(join(owner, "📦️packages/🦀️rust/Cargo.toml"), "utf8");
  const actual = (Bun.TOML.parse(manifest) as any).dependencies;
  const oracle = (toml.parse(manifest) as any).dependencies;
  expect(actual).toEqual(oracle);
  expect(actual["semio-hub-stdio-catalog"]).toBeUndefined();
  expect(actual["semio-hub-stdio-catalog-definition"]).toBeDefined();
  expect(Object.keys(actual).filter(name => /^semio-s-artifact-stdio-(?:binary|md|epw|idf|txt|xml|gltf|pdf)$/.test(name)).sort()).toEqual(["semio-s-artifact-stdio-binary", "semio-s-artifact-stdio-epw", "semio-s-artifact-stdio-idf", "semio-s-artifact-stdio-md"]);
  const source = readFileSync(join(owner, "🔌️plugin/🦀️.rs"), "utf8");
  expect(source).toContain("semio_hub_stdio_catalog_definition::prepared_assembly()");
  expect(source).toContain("plan.apply_prepared(builder, definitions)");
});

for (const row of cases.discovery) test(`Stdio contribution discovery: ${row.id}`, () => {
  const outputs = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!outputs) throw Error("SEMIO_TEST_ARTIFACT_DIR must name caller-owned test outputs");
  mkdirSync(outputs, { recursive: true });
  const scratch = mkdtempSync(join(outputs, "stdio-discovery-"));
  try {
    const hub = join(scratch, "hub");
    const component = join(hub, COMPONENT_MANIFEST);
    const artifacts = join(scratch, "artifacts");
    const artifact = join(artifacts, row.id);
    mkdirSync(dirname(component), { recursive: true });
    mkdirSync(artifact, { recursive: true });
    const relativeArtifacts = relative(dirname(component), artifacts).split(sep).join("/");
    writeFileSync(component, `[package.metadata.semio.sources]\nartifacts = [${JSON.stringify(relativeArtifacts)}]\n`);
    if (row.package) {
      const metadata = { ...(row.role ? { role: row.role } : {}), ...(row.authority ? { composition: { manifest: false } } : {}) };
      const manifest = toml.stringify({ package: { name: row.id, metadata: { semio: metadata } } });
      expect(Bun.TOML.parse(manifest)).toEqual(toml.parse(manifest));
      const path = join(artifact, "📦️packages/🦀️rust/Cargo.toml");
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, manifest);
    }
    if (row.declaration) {
      const path = join(artifact, row.declaration);
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, "{}");
    }
    const read = () => readStdioCompositionInputs(scratch, hub);
    if (row.error) expect(read).toThrow(`${row.error}: ${row.id}`);
    else expect(read()).toEqual([]);
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
});

test("family guests declare logical kinds from their exact authored factories", () => {
  const factories = readStdioCompositionInputs(root, owner).flatMap(input => input.contribution.nativeFactories);
  for (const component of compositionOwners().filter(entry => entry.id !== "stdio")) {
    const expected = factories.filter(factory => factory.owner === component.id).map(factory => factory.factoryId).sort();
    const source = readFileSync(join(owner, component.root), "utf8");
    const selectors = source.split("\n").filter(line => line.includes("matches!(factory.id"));
    const actual = selectors.flatMap(line => [...line.matchAll(/"([^"]+)"/g)].map(match => match[1])).sort();
    expect(actual).toEqual(expected);
    expect(source.match(/native_codec_kind_specs\(native_factories\)/g)?.length ?? 0).toBe(expected.length > 0 ? 1 : 0);
  }
});

test("the catalog owner routes every mounted surface through a library and preserves registration order", () => {
  const authority = JSON.parse(readFileSync(join(owner, "🧩️composition/🔣️.json"), "utf8"));
  expect(new Ajv({ strict: false }).compile(ownerSchema)(authority)).toBe(true);
  const catalog = (authority.owners as CompositionOwner[]).find((entry) => entry.id === mounted.owner)!;
  expect(catalog.appLibraries).toHaveLength(mounted.variants.length);
  const oracle = new Database(":memory:");
  const variants = oracle.query<{ variant: string }, [string]>(
    "SELECT variant.value AS variant FROM json_each(?1) AS lib, json_each(lib.value, '$.variants') AS variant",
  ).all(JSON.stringify(catalog.appLibraries)).map((row) => row.variant);
  oracle.close();
  expect(variants).toEqual(mounted.variants);
  const apps = readStdioCompositionInputs(root, owner).flatMap((input) => input.contribution.apps)
    .filter((app) => app.owner === mounted.owner).sort((a, b) => a.order - b.order);
  expect(apps.map((app) => app.variant)).toEqual(mounted.variants);
  const router = readFileSync(join(owner, catalog.root), "utf8");
  for (const application of catalog.appLibraries!) {
    const directory = join(owner, dirname(application.root));
    const manifest = readFileSync(join(directory, "📦️packages/🦀️rust/Cargo.toml"), "utf8");
    const packageInfo = Bun.TOML.parse(manifest) as any;
    expect(packageInfo).toEqual(toml.parse(manifest));
    expect(packageInfo.lib["crate-type"]).toBeUndefined();
    expect(existsSync(join(directory, COMPONENT_MANIFEST))).toBe(false);
    const source = readFileSync(join(owner, application.root), "utf8");
    expect(source).toContain(`pub enum ${application.enum}: PluginApp`);
    for (const variant of application.variants) expect(source).toContain(`${variant}(VcsArtifactApp<`);
    expect(router).toContain(`${packageInfo.package.name.replaceAll("-", "_")}::${application.enum}`);
    const registrationDirectory = join(directory, "🪪️registration");
    const registrationInfo = Bun.TOML.parse(readFileSync(join(registrationDirectory, "📦️packages/🦀️rust/Cargo.toml"), "utf8")) as any;
    const registrationSource = readFileSync(join(registrationDirectory, "🦀️.rs"), "utf8");
    expect(registrationInfo.lib["crate-type"]).toBeUndefined();
    expect(registrationInfo.dependencies[packageInfo.package.name]).toEqual({ path: "../../../📦️packages/🦀️rust" });
    for (const variant of application.variants) {
      expect(registrationSource).toContain(`pub struct ${variant}Create;`);
      expect(registrationSource).toContain(`type App = ${packageInfo.package.name.replaceAll("-", "_")}::${application.enum};`);
    }
  }
  expect([...router.matchAll(/builder = builder\.registered::<[a-z0-9_]+::([A-Za-z0-9]+)Create>/gu)].map((match) => match[1]))
    .toEqual(apps.map((app) => app.variant));
  expect(router).not.toMatch(/builder = builder\.(?:editor|viewer)::</u);
  expect(router).not.toContain("impl From<VcsArtifactApp<");
  expect(router).not.toContain("builder.component(");
});

for (const [id, libraries, surfaces] of [["stdio-office", 5, 10], ["stdio-documents", 3, 14]] as const) test(`${id} app partitions preserve every registered surface in contribution order`, () => {
  const office = compositionOwners().find((entry) => entry.id === id)!;
  const apps = readStdioCompositionInputs(root, owner).flatMap((input) => input.contribution.apps)
    .filter((app) => app.owner === office.id).sort((a, b) => a.order - b.order);
  expect(apps).toHaveLength(surfaces);
  expect(office.appLibraries).toHaveLength(libraries);
  const oracle = new Database(":memory:");
  const variants = oracle.query<{ variant: string }, [string]>("SELECT variant.value AS variant FROM json_each(?1) AS lib, json_each(lib.value, '$.variants') AS variant").all(JSON.stringify(office.appLibraries)).map((row) => row.variant);
  oracle.close();
  expect(variants).toEqual(apps.map((app) => app.variant));
  const router = readFileSync(join(owner, office.root), "utf8");
  expect([...router.matchAll(/builder = builder\.registered::<[a-z0-9_]+::([A-Za-z0-9]+)Create>/gu)].map((match) => match[1])).toEqual(variants);
  expect(router).not.toMatch(/builder = builder\.(?:editor|viewer)::</u);
});

for (const row of cases.cases) test(`production preparation isolates examples: ${row.id}`, () => {
  const outputs = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!outputs) throw Error("SEMIO_TEST_ARTIFACT_DIR must name caller-owned test outputs");
  mkdirSync(outputs, { recursive: true });
  const scratch = mkdtempSync(join(outputs, "stdio-production-"));
  try {
    const owners = compositionOwners();
    const packageManifest = "📦️packages/🦀️rust/Cargo.toml";
    const paths = ["🧩️composition/🔣️.json", "📇️publication/📜️native-catalog.json", "📇️publication/🔣️.json", CATALOG_MANIFEST, BRIDGE_MANIFEST];
    for (const entry of owners) {
      const base = entry.main ? "." : dirname(entry.root);
      paths.push(join(base, packageManifest), join(base, COMPONENT_MANIFEST));
      const partitions = (entry.appLibraries ?? entry.shards).flatMap((partition) => [partition, ...(partition.appLibraries ?? [])]);
      paths.push(...partitions.map((partition) => join(dirname(partition.root), packageManifest)));
      if (entry.appLibraries) paths.push(...partitions.map((partition) => join(dirname(partition.root), "🪪️registration", packageManifest)));
    }
    for (const path of paths) {
      const target = join(scratch, path);
      mkdirSync(dirname(target), { recursive: true });
      writeFileSync(target, readFileSync(join(owner, path)));
    }
    const manifestPath = join(scratch, COMPONENT_MANIFEST);
    const manifest = toml.parse(readFileSync(manifestPath, "utf8")) as any;
    const artifacts = manifest.package.metadata.semio.sources.artifacts.map((path: string) => resolve(owner, dirname(COMPONENT_MANIFEST), path));
    const original = readFileSync(manifestPath, "utf8");
    const declaration = original.match(/^artifacts\s*=.*$/mu);
    if (!declaration) throw Error("Composition artifact input authority missing");
    writeFileSync(manifestPath, original.replace(declaration[0], "artifacts = " + JSON.stringify(artifacts)));
    const examples = new Map<string, string>();
    if (row.examplesPresent) for (const path of cases.examplePaths) {
      const bytes = readFileSync(join(owner, path), "utf8");
      mkdirSync(dirname(join(scratch, path)), { recursive: true });
      writeFileSync(join(scratch, path), bytes);
      examples.set(path, bytes);
    }
    expect(() => prepareStdioCatalogDefinition(root, scratch)).not.toThrow();
    expect(() => prepareStdioCatalogDefinition(root, scratch, { validateComposition: true })).toThrow();
    const result = prepareStdioComposition(root, scratch);
    expect(() => prepareStdioCatalogDefinition(root, scratch, { validateComposition: true })).not.toThrow();
    const catalogRust = join(scratch, "🤖️generated/🧩️composition/🦀️.rs");
    const catalogExpected = readFileSync(catalogRust, "utf8");
    const definitionOutput = join(scratch, "🤖️generated/📜️catalog/🗜️.bin");
    const definitionBefore = readFileSync(definitionOutput);
    writeFileSync(catalogRust, catalogExpected.replace("#[cfg(not(target_arch = \"wasm32\"))]", "#[cfg(target_arch = \"wasm32\")]"));
    expect(() => prepareStdioCatalogDefinition(root, scratch, { validateComposition: true })).toThrow("Stdio catalog Rust is stale");
    expect(readFileSync(definitionOutput)).toEqual(definitionBefore);
    writeFileSync(catalogRust, catalogExpected);
    rmSync(join(scratch, "🤖️generated"), { recursive: true, force: true });
    expect(runStdioPreparationV1(["prepare-catalog-definition"], root, join(scratch, "x", "y"))).toBe(true);
    expect(readFileSync(catalogRust, "utf8")).toBe(catalogExpected);
    expect(readFileSync(definitionOutput)).toEqual(definitionBefore);
    rmSync(join(scratch,"🤖️generated/🧪️editor-laws"),{recursive:true,force:true});
    prepareStdioComposition(root,scratch,cases.selectedMain.owner);
    const mainManifest=join(scratch,"📦️packages/🦀️rust/Cargo.toml"), mainParsed=toml.parse(readFileSync(mainManifest,"utf8")) as any;
    expect(readFileSync(join(scratch, owners.find(entry => entry.main)!.root), "utf8")).toBe(readFileSync(join(owner, owners.find(entry => entry.main)!.root), "utf8"));
    expect(mainParsed.dependencies).toEqual((toml.parse(readFileSync(join(owner, "📦️packages/🦀️rust/Cargo.toml"), "utf8")) as any).dependencies);
    const lawTests=(mainParsed.test as {name:string;path:string}[]).filter(test=>test.name.startsWith("editor_catalog_"));
    expect(lawTests.length).toBeGreaterThanOrEqual(cases.selectedMain.minimumLawTargets);
    const prepareRoot=join(owner,"📦️packages/🦀️rust/🛠️prepare"), declared=(JSON.parse(readFileSync(join(prepareRoot,"📋️project.json"),"utf8")) as {targets:{prepare:{outputs:string[]}}}).targets.prepare.outputs.map(path=>relative(owner,resolve(prepareRoot,path.replace("{projectRoot}/",""))));
    for(const entry of lawTests){const path=resolve(dirname(mainManifest),entry.path);expect(existsSync(path),entry.name).toBe(true);expect(declared,entry.name).toContain(relative(scratch,path));}
    expect(existsSync(join(scratch,"🤖️generated/🧪️editor-laws/🦀️.rs"))).toBe(true);
    const selectedRoot = join(scratch, owners.find(entry => entry.id === "stdio-text")!.root), otherRoot = join(scratch, owners.find(entry => entry.id === "stdio-cad")!.root), selectedBefore = readFileSync(selectedRoot,"utf8"), otherBefore = readFileSync(otherRoot,"utf8");
    writeFileSync(selectedRoot,"selected sentinel");writeFileSync(otherRoot,"other sentinel");
    expect(()=>prepareStdioComposition(root,scratch,"unknown-owner")).toThrow("Unknown Stdio composition owner");
    expect(readFileSync(selectedRoot,"utf8")).toBe("selected sentinel");expect(readFileSync(otherRoot,"utf8")).toBe("other sentinel");
    const lawPath=resolve(dirname(mainManifest),lawTests[0]!.path),lawBefore=readFileSync(lawPath,"utf8");writeFileSync(lawPath,"law sentinel");
    prepareStdioComposition(root,scratch,"stdio-text");expect(readFileSync(selectedRoot,"utf8")).toBe(selectedBefore);expect(readFileSync(otherRoot,"utf8")).toBe("other sentinel");expect(readFileSync(lawPath,"utf8")).toBe("law sentinel");writeFileSync(lawPath,lawBefore);
    const first=readFileSync(selectedRoot,"utf8");prepareStdioComposition(root,scratch,"stdio-text");expect(readFileSync(selectedRoot,"utf8")).toBe(first);expect(readFileSync(otherRoot,"utf8")).toBe("other sentinel");writeFileSync(otherRoot,otherBefore);
    writeFileSync(selectedRoot, "selected sentinel");
    writeFileSync(otherRoot, "other sentinel");
    prepareStdioComposition(root, scratch, undefined, "stdio-cad");
    expect(readFileSync(selectedRoot, "utf8")).toBe(selectedBefore);
    expect(readFileSync(otherRoot, "utf8")).toBe("other sentinel");
    prepareStdioComposition(root, scratch, "stdio-cad");
    expect(readFileSync(otherRoot, "utf8")).toBe(otherBefore);
    const authorityPath=join(scratch,"🧩️composition/🔣️.json"),authorityBefore=readFileSync(authorityPath,"utf8"),authority=JSON.parse(authorityBefore),textOwner=authority.owners.find((entry:CompositionOwner)=>entry.id==="stdio-text"),cadOwner=authority.owners.find((entry:CompositionOwner)=>entry.id==="stdio-cad"),collision=join(dirname(textOwner.appLibraries[0].root),"🪪️registration/🦀️.rs"),collisionPath=join(scratch,collision),collisionBefore=readFileSync(collisionPath,"utf8"),componentSource=readFileSync(join(scratch,dirname(cadOwner.root),COMPONENT_MANIFEST),"utf8"),componentCollision=join(scratch,dirname(collision),COMPONENT_MANIFEST);
    mkdirSync(dirname(componentCollision),{recursive:true});writeFileSync(componentCollision,componentSource);cadOwner.root=collision;writeFileSync(authorityPath,JSON.stringify(authority));
    prepareStdioComposition(root,scratch,"stdio-text");expect(readFileSync(collisionPath,"utf8")).toBe(collisionBefore);writeFileSync(authorityPath,authorityBefore);
    expect(result.contributions).toBeGreaterThan(0);
    expect(result.apps).toBeGreaterThan(0);
    expect(result.receipts).toBeGreaterThan(0);
    const prepared = readFileSync(manifestPath, "utf8");
    expect(Bun.TOML.parse(prepared)).toEqual(toml.parse(prepared));
    const oracle = new Database(":memory:");
    try {
      const constructor = oracle.query<{ call: string }, [string, string, string, string, string]>("select printf('%s::<%s, %s>::%s(\"%s\")', ?1, ?2, ?3, ?4, ?5) as call");
      for (const component of owners) {
        const expected = constructor.get(cases.builder.type, cases.builder.labelState, component.enum, cases.builder.method, component.id);
        expect(expected).not.toBeNull();
        expect(readFileSync(join(scratch, component.root), "utf8")).toContain(expected!.call);
        for (const shard of component.shards) {
          const dispatcher = readFileSync(join(scratch, shard.root), "utf8");
          expect(dispatcher).toMatch(/^#!\[recursion_limit = "256"\]$/mu);
          const libraries = shard.appLibraries ?? [];
          for (const library of libraries) {
            const leaf = readFileSync(join(scratch, library.root), "utf8");
            expect(leaf).toMatch(/^#!\[recursion_limit = "256"\]$/mu);
            expect(dispatcher).toContain(`::${library.enum}`);
          }
        }
      }
    } finally {
      oracle.close();
    }
    let writes = 0;
    for (const path of cases.examplePaths) {
      if (row.examplesPresent) writes += Number(readFileSync(join(scratch, path), "utf8") !== examples.get(path));
      else writes += Number(existsSync(join(scratch, path)));
    }
    expect(writes).toBe(cases.expectedExampleWrites);
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
});

test("every runtime shard of an owner is one deployable component: the hub registers it by its crate name in shard order and its component crate builds its own cdylib", () => {
  const owners = compositionOwners();
  const sharded = owners.filter(entry => entry.shards.length > 0);
  expect(sharded.map(entry => entry.id)).toContain("stdio-pdf");
  for (const entry of sharded) {
    const hub = readFileSync(join(owner, entry.root), "utf8");
    const registered = [...hub.matchAll(/builder = builder\.component\("([^"]+)"\);/gu)].map(match => match[1]!);
    const crates = entry.shards.map(shard => (toml.parse(readFileSync(join(owner, dirname(shard.root), "📦️packages/🦀️rust/Cargo.toml"), "utf8")) as any).package.name as string);
    expect(registered, entry.id).toEqual(crates);
    for (const [index, shard] of entry.shards.entries()) {
      const component = toml.parse(readFileSync(join(owner, dirname(shard.root), COMPONENT_MANIFEST), "utf8")) as any;
      expect(component.package.name, entry.id).toBe(`${crates[index]}-component`);
      expect(component.lib["crate-type"], entry.id).toEqual(["cdylib"]);
      const entrypoint = readFileSync(join(owner, dirname(shard.root), "🧩️component/🦀️.rs"), "utf8");
      expect(entrypoint, entry.id).toContain(`${crates[index]!.replaceAll("-", "_")}::plugin`);
      const shardRoot = readFileSync(join(owner, shard.root), "utf8");
      expect(shardRoot, entry.id).toContain(`builder.component(${JSON.stringify(crates[index])})`);
      const libraries = shard.appLibraries ?? [];
      const manifestDirectory = join(owner, dirname(shard.root), "📦️packages/🦀️rust");
      const dependencies = (toml.parse(readFileSync(join(manifestDirectory, "Cargo.toml"), "utf8")) as any).dependencies;
      if (libraries.length) {
        const oracle = new Database(":memory:");
        try {
          const names = oracle.query<{ name: string }, [string]>(
            "select variant.value as name from json_each(?1) library, json_each(library.value, '$.variants') variant order by name",
          ).all(JSON.stringify(libraries)).map(row => row.name);
          expect(names, shard.enum).toEqual([...shard.variants].sort());
        } finally { oracle.close(); }
        expect([...shardRoot.matchAll(/impl From<VcsArtifactApp</gu)], shard.enum).toHaveLength(shard.variants.length);
      }
      for (const library of libraries.length ? libraries : [shard]) {
        const leaf = readFileSync(join(owner, library.root), "utf8");
        const libraryManifest = join(owner, dirname(library.root), "📦️packages/🦀️rust/Cargo.toml");
        const packageInfo = toml.parse(readFileSync(libraryManifest, "utf8")) as any;
        expect(packageInfo.lib["crate-type"]).toBeUndefined();
        if (libraries.length) {
          expect(shardRoot).toContain(`${packageInfo.package.name.replaceAll("-", "_")}::${library.enum}`);
          expect(dependencies[packageInfo.package.name]).toEqual({ path: relative(manifestDirectory, dirname(libraryManifest)).split(sep).join("/") });
          expect(existsSync(join(owner, dirname(library.root), COMPONENT_MANIFEST))).toBe(false);
        }
        for (const variant of library.variants) expect(leaf, `${entry.id} ${variant}`).toContain(`${variant}(`);
      }
    }
    expect(new Set(registered).size, entry.id).toBe(registered.length);
  }
});
