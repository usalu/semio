import { jsonSchemaSubsetValueEquals, validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { parse as parseToml } from "@iarna/toml";
import { buildSync } from "esbuild";
import { spawnSync } from "node:child_process";
import { examplesForApp } from "@semio-tech/framework-manifest";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { discoverPluginBuildTargets, generatePluginRegistry, generatePluginRegistryReport, parseComponentSourceOwnerV1, parseCompiledComponentOwnerV1, parseRegistryChannelDiagnosticsV1 } from "../🟦️.ts";
import { REGISTRY_HOST_APP_CHANNEL_VERSION } from "../../🧬️schema/🟦️.ts";
import contract from "../🧬️schema/🔣️.json";
import corpus from "./🧫️fixtures/🔣️.json";
import missingDescriptor from "./🧫️fixtures/missing-descriptor.json";
import { identityInstallationSchema as identity } from "@semio-tech/framework/identity/installation/schema";
import { parseComponentSourceRowV1, parseCompiledComponentRowV1, parseDeployedRegistryEntryV1, parsePluginBuildTargetV1 } from "../🧬️schema/🟦️.ts";
import { loadProductFunctionsV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";

const parsers = { source: parseComponentSourceRowV1, target: parsePluginBuildTargetV1, compiled: parseCompiledComponentRowV1, deployed: parseDeployedRegistryEntryV1 };
const names = { source: "ComponentSourceOwnerV1", target: "PluginBuildTargetV1", compiled: "CompiledComponentOwnerV1", deployed: "DeployedRegistryEntryV1" };
test("source, build target, compiled and deployed contracts agree with independent AJV", () => {
  const ajv = new Ajv({ strict: false }).addSchema(identity).addSchema(contract);
  
  for (const row of corpus.cases) {
    const stage = row.stage as keyof typeof parsers;
    const oracle = ajv.compile({ $ref: `${contract.$id}#/$defs/${names[stage]}` });
    expect(oracle(row.value), row.name).toBe(row.valid);
    if (row.valid) {
      const parsed = parsers[stage](row.value);
      expect(parsed, row.name).toMatchObject(row.value);
      expect(row.value, row.name).toMatchObject(parsed);
    }
    else expect(() => parsers[stage](row.value), row.name).toThrow();
  }
});


test("independent Node executes every authored stage vector", () => {
  const program = `import * as api from ${JSON.stringify(resolve(import.meta.dirname, "../🧬️schema/🟦️.ts"))}; const rows=${JSON.stringify(corpus.cases)}; const parsers={source:api.parseComponentSourceRowV1,target:api.parsePluginBuildTargetV1,compiled:api.parseCompiledComponentRowV1,deployed:api.parseDeployedRegistryEntryV1}; console.log(JSON.stringify(rows.map(row=>{try{parsers[row.stage](row.value);return true}catch{return false}})));`;
  const result = buildSync({ stdin: { contents: program, resolveDir: import.meta.dirname }, bundle: true, platform: "node", format: "esm", write: false });
  const node = spawnSync("node", ["--input-type=module"], { input: result.outputFiles[0]!.text, encoding: "utf8" });
  expect(node.status, node.stderr).toBe(0);
  expect(JSON.parse(node.stdout)).toEqual(corpus.cases.map(row => row.valid));
});

test("real source and descriptor admission preserves compiled-only ownership", () => {
  const output = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!output) throw Error("Component owner law requires ticket artifacts");
  mkdirSync(output, { recursive: true });
  const root = mkdtempSync(join(output, "component-owner-"));
  try {
    const cargo = join(root, "owner/📦️packages/🦀️rust/Cargo.toml");
    mkdirSync(dirname(cargo), { recursive: true });
    writeFileSync(cargo, corpus.source.cargo);
    const toml = parseToml(corpus.source.cargo) as { package: { metadata: { component: { package: string }; semio: { "component-kind": string } } } };
    const source = parseComponentSourceOwnerV1(cargo, root);
    expect(source.packageId).toBe(toml.package.metadata.component.package);
    expect(toml.package.metadata.semio["component-kind"]).toBe(source.role);
    expect(source.directoryName).toBeUndefined();
    for (const field of ["capabilities", "contributes", "activationEvents", "extensionPoints", "hashes"]) expect(Object.hasOwn(source, field)).toBe(false);
    expect(() => parseCompiledComponentOwnerV1(cargo, root)).toThrow();
    const descriptor = join(root, "owner/🔣️.json");
    writeFileSync(descriptor, JSON.stringify(corpus.source.descriptor));
    const compiled = parseCompiledComponentOwnerV1(cargo, root);
    expect(compiled).toEqual({ ...source, ...corpus.source.compiled });
    expect(() => parseDeployedRegistryEntryV1(compiled)).toThrow();
    writeFileSync(cargo, corpus.source.cargo + `deployment-directory=${JSON.stringify(corpus.source.directoryName)}\n`);
    expect(corpus.source.directoryName).toBe(parseDeployedRegistryEntryV1(parseCompiledComponentOwnerV1(cargo, root)).directoryName);
    writeFileSync(descriptor, JSON.stringify({ ...corpus.source.descriptor, packageId: "semio:other" }));
    expect(() => parseCompiledComponentOwnerV1(cargo, root)).toThrow(/identity/);
    writeFileSync(descriptor, JSON.stringify({ ...corpus.source.descriptor, executionProtocol: { appChannelVersion: 19 } }));
    expect(() => parseCompiledComponentOwnerV1(cargo, root)).toThrow(/registry descriptor/);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

const staleFixtureOwners = (root: string) => {
  const owner = (id: string, channel: number, dependsOn: readonly string[] = []) => {
    const manifestPath = `${id}/📦️packages/🦀️rust/Cargo.toml`;
    mkdirSync(join(root, dirname(manifestPath)), { recursive: true });
    const cargo = corpus.source.cargo.replace('name = "portable-component"', `name = "${id}-component"`).replace('package = "semio:portable"', `package = "semio:${id}"`);
    writeFileSync(join(root, manifestPath), `${cargo}${dependsOn.length ? `depends-on = ${JSON.stringify(dependsOn)}\n` : ""}deployment-directory=${JSON.stringify(`🧪️${id}`)}\n`);
    writeFileSync(join(root, id, "🔣️.json"), JSON.stringify({ ...corpus.source.descriptor, packageId: `semio:${id}`, manifest: { ...corpus.source.descriptor.manifest, pluginId: id }, executionProtocol: { appChannelVersion: channel } }));
    return { lang: "🦀️rust", manifestPath };
  };
  return [owner("fresh", REGISTRY_HOST_APP_CHANNEL_VERSION), owner("stale", REGISTRY_HOST_APP_CHANNEL_VERSION - 1), owner("dependent", REGISTRY_HOST_APP_CHANNEL_VERSION, ["stale"])] as never;
};

test("dev generation withholds a plugin whose committed descriptor is invalid and the refusing gate names the reason", () => {
  const output = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!output) throw Error("Invalid-descriptor registry law requires ticket artifacts");
  mkdirSync(output, { recursive: true });
  const root = mkdtempSync(join(output, "invalid-descriptor-"));
  try {
    const owners = ["fresh", "broken"].map((id) => {
      const manifestPath = `${id}/📦️packages/🦀️rust/Cargo.toml`;
      mkdirSync(join(root, dirname(manifestPath)), { recursive: true });
      const cargo = corpus.source.cargo.replace('name = "portable-component"', `name = "${id}-component"`).replace('package = "semio:portable"', `package = "semio:${id}"`);
      writeFileSync(join(root, manifestPath), `${cargo}deployment-directory=${JSON.stringify(`🧪️${id}`)}\n`);
      const manifest = { ...corpus.source.descriptor.manifest, pluginId: id, ...(id === "broken" ? { label: "Broken" } : {}) };
      writeFileSync(join(root, id, "🔣️.json"), JSON.stringify({ ...corpus.source.descriptor, packageId: `semio:${id}`, manifest }));
      return { lang: "🦀️rust", manifestPath };
    }) as never;
    const report = generatePluginRegistryReport(root, { packages: owners, staleChannel: "exclude" });
    expect(report.entries.map((entry) => entry.pluginId)).toEqual(["fresh"]);
    expect(report.diagnostics).toEqual([{ code: "invalid-descriptor", pluginId: "broken", cratePath: "broken/📦️packages/🦀️rust", detail: expect.stringContaining("label") }]);
    expect(parseRegistryChannelDiagnosticsV1(`${JSON.stringify(report.diagnostics, null, 2)}\n`)).toEqual(report.diagnostics);
    expect(() => generatePluginRegistryReport(root, { packages: owners, staleChannel: "refuse" })).toThrow(/descriptors refused .*broken \(broken\/📦️packages\/🦀️rust\): .*label/);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("dev generation withholds an absent descriptor leaf but rejects unsafe ancestry", async () => {
  const output = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!output) throw Error("Missing-descriptor registry law requires ticket artifacts");
  mkdirSync(output, { recursive: true });
  const root = mkdtempSync(join(output, "missing-descriptor-"));
  try {
    const packages = staleFixtureOwners(root);
    rmSync(join(root, "stale/🔣️.json"));
    const report = generatePluginRegistryReport(root, { packages, staleChannel: "exclude" });
    const result = { entries: report.entries.map((entry) => entry.pluginId), diagnostics: report.diagnostics };
    const expected = { entries: missingDescriptor.entries, diagnostics: [...parseRegistryChannelDiagnosticsV1(JSON.stringify(missingDescriptor.diagnostics))] };
    expect(result).toEqual(expected);
    expect(new Ajv({ strict: false }).compile({ const: expected })(result)).toBe(true);
    expect(() => generatePluginRegistryReport(root, { packages, staleChannel: "refuse" })).toThrow(/descriptors refused .*stale/);
    const { registryCatalogInputView } = await import("@semio-tech/repo-lib/inventory");
    const view = registryCatalogInputView(root, (await import("../🟦️.ts")).TAXONOMY);
    for (const { path, kind } of missingDescriptor.unsafe) {
      const unsafe = { ...view, kind: (input: string) => input === path ? kind as "file" | "directory" | "symlink" | null : view.kind(input) };
      expect(() => generatePluginRegistryReport(root, { packages, view: unsafe, staleChannel: "exclude" })).toThrow(/no-follow ancestry/);
    }
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("dev generation withholds stale-channel plugins and their dependents while the refusing gate names them", () => {
  const output = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!output) throw Error("Stale-channel registry law requires ticket artifacts");
  mkdirSync(output, { recursive: true });
  const root = mkdtempSync(join(output, "stale-channel-"));
  try {
    const packages = staleFixtureOwners(root);
    const report = generatePluginRegistryReport(root, { packages, staleChannel: "exclude" });
    expect(report.entries.map((entry) => entry.pluginId)).toEqual(["fresh"]);
    expect(report.diagnostics).toEqual([
      { code: "stale-channel-dependency", pluginId: "dependent", cratePath: "dependent/📦️packages/🦀️rust", dependency: "stale" },
      { code: "stale-channel", pluginId: "stale", cratePath: "stale/📦️packages/🦀️rust", descriptorChannel: REGISTRY_HOST_APP_CHANNEL_VERSION - 1, hostChannel: REGISTRY_HOST_APP_CHANNEL_VERSION },
    ]);
    expect(parseRegistryChannelDiagnosticsV1(`${JSON.stringify(report.diagnostics, null, 2)}\n`)).toEqual(report.diagnostics);
    expect(() => generatePluginRegistry(root, { packages })).toThrow(/stale-channel descriptors refused .*stale \(stale\/📦️packages\/🦀️rust\)/);
    expect(() => generatePluginRegistryReport(root, { packages, staleChannel: "refuse" })).toThrow(/stale-channel descriptors refused/);
    expect(() => parseRegistryChannelDiagnosticsV1(JSON.stringify([{ ...report.diagnostics[1], extra: true }]))).toThrow(/undeclared shape/);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("a withheld stale-channel row is still a build target while deployment keeps refusing it", async () => {
  const output = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!output) throw Error("Stale-channel build-target law requires ticket artifacts");
  mkdirSync(output, { recursive: true });
  const root = mkdtempSync(join(output, "stale-build-target-"));
  const { resolvePluginBuildTargets } = await import("@semio-tech/framework-plugin/build/plan");
  const previousOnly = process.env.SEMIO_PLUGIN_ONLY;
  delete process.env.SEMIO_PLUGIN_ONLY;
  try {
    const packages = staleFixtureOwners(root);
    const deployed = generatePluginRegistryReport(root, { packages, staleChannel: "exclude" }).entries.map((entry) => entry.pluginId);
    const targets = discoverPluginBuildTargets(root, { packages });
    expect(deployed).toEqual(["fresh"]);
    expect(targets.map((target) => target.pluginId)).toEqual(["dependent", "fresh", "stale"]);
    for (const target of targets) expect(String(target.directoryName), target.pluginId).toBe(`🧪️${target.pluginId}`);
    const catalog = { entries: targets, playgrounds: [] };
    expect(resolvePluginBuildTargets(undefined, catalog).map((target) => target.pluginId)).toEqual(["dependent", "fresh", "stale"]);
    expect(resolvePluginBuildTargets("dependent", catalog).map((target) => target.pluginId)).toEqual(["dependent", "stale"]);
    expect(resolvePluginBuildTargets("stale", catalog).map((target) => target.pluginId)).toEqual(["stale"]);
    expect(() => resolvePluginBuildTargets("absent", catalog)).toThrow(/no program build targets/);
    process.env.SEMIO_PLUGIN_ONLY = "stale";
    expect(resolvePluginBuildTargets(undefined, catalog).map((target) => target.pluginId)).toEqual(["stale"]);
    process.env.SEMIO_PLUGIN_ONLY = "absent";
    expect(() => resolvePluginBuildTargets(undefined, catalog)).toThrow(/matched no plugin crates/);
    expect(() => generatePluginRegistry(root, { packages })).toThrow(/stale-channel descriptors refused/);
  } finally {
    if (previousOnly === undefined) delete process.env.SEMIO_PLUGIN_ONLY; else process.env.SEMIO_PLUGIN_ONLY = previousOnly;
    rmSync(root, { recursive: true, force: true });
  }
}, 120000);

test("JSON-schema equality preserves array order and ignores object member order", () => {
  const ajv = new Ajv({ strict: false });
  for (const row of corpus.comparisons) {
    expect(ajv.compile({ const: row.left })(row.right), row.name).toBe(row.equal);
    expect(jsonSchemaSubsetValueEquals(row.left, row.right), row.name).toBe(row.equal);
    const schema = { type: "array", uniqueItems: true };
    expect(validateJsonSchemaSubset(schema, [row.left, row.right]).length === 0).toBe(ajv.compile(schema)([row.left, row.right]));
  }
});


test("playground example discovery respects the editor and viewer dialects", async () => {
  const { declaredExampleIdsForPlayground, discoverExamplesForPlayground } = await import("../../🎮️playground/🔎️discovery/🟦️.ts");
  const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!, "dialect-playground-"));
  const cratePath = "owner/📦️packages/🦀️rust";
  mkdirSync(join(root, cratePath), { recursive: true });
  writeFileSync(join(root, cratePath, "Cargo.toml"), '[package]\nname="owner"\n[package.metadata.semio.sources]\nartifacts=["../../🗿️artifacts"]\n');
  for (const id of ["demo", "house", "office", "checks", "other"]) {
    const folder = join(root, "owner/🗿️artifacts/🏢️model/📚️examples", `🏢️${id}`);
    mkdirSync(folder, { recursive: true });
    writeFileSync(join(folder, "🦀️.rs"), "");
  }
  const dialect = { artifactKind: "s.bim.model", standard: "1", subset: "*" };
  const editor = { id: "s.bim.model@1/*#editor", dialect };
  const viewer = { id: "s.bim.model@1/*#viewer", dialect };
  const empty = { id: "s.bim.model@2/*#editor", dialect: { ...dialect, standard: "2" } };
  const examples = ["demo", "house", "office"].map(id => ({ id, dialect }));
  examples.push({ id: "other", dialect: { ...dialect, subset: "other" } });
  const descriptor = { manifest: { apps: [editor, viewer, empty], examples } };
  for (const app of [editor, viewer, empty]) {
    const ids = discoverExamplesForPlayground(root, cratePath, declaredExampleIdsForPlayground(descriptor, app.id));
    expect(ids).toEqual(examplesForApp(examples, app).map(example => example.id));
  }
});

test("source playground catalogs retain example membership while compiled channels are withheld", async () => {
  const { generateWithheldPlaygroundRegistry } = await import("../../🎮️playground/🔎️discovery/🟦️.ts");
  const { registryCatalogInputView } = await import("@semio-tech/repo-lib/inventory");
  const output = process.env.SEMIO_TEST_ARTIFACT_DIR!;
  const root = mkdtempSync(join(output, "source-playground-")), cratePath = "owner/📦️packages/🦀️rust";
  const cargo = '[package]\nname="owner"\n[[package.metadata.semio.playground]]\nvariant="owner"\napp="owner.drawing@1/*#editor"\nports={react=6000,wgpu=6100}\nengines=["engine/📦️packages/🦀️rust"]\n[package.metadata.semio.sources]\nartifacts=["../../🗿️artifacts"]\n';
  mkdirSync(join(root,cratePath),{recursive:true});writeFileSync(join(root,cratePath,"Cargo.toml"),cargo);
  const examples = ["🎬️demo","🎬️demo-session"];
  for(const example of examples){const folder=join(root,"owner/🗿️artifacts/🖍️drawing/📚️examples",example);mkdirSync(folder,{recursive:true});writeFileSync(join(folder,"🦀️.rs"),"");}
  const [row]=generateWithheldPlaygroundRegistry(root,[{code:"stale-channel",pluginId:"owner",cratePath,descriptorChannel:REGISTRY_HOST_APP_CHANNEL_VERSION-1,hostChannel:REGISTRY_HOST_APP_CHANNEL_VERSION}],registryCatalogInputView(root,(await import("../🟦️.ts")).TAXONOMY));
  const parsed = parseToml(cargo) as { package: { metadata: { semio: { playground: { engines: string[]; ports: {react:number;wgpu:number} }[] } } } };
  expect(row!.examples).toEqual(["demo","demo-session"]);const dialect={artifactKind:"owner.drawing",standard:"1",subset:"*"};expect(examplesForApp(row!.examples.map(id=>({id,dialect})),{dialect}).map(example=>example.id)).toEqual(["demo","demo-session"]);expect(row!.engines).toEqual(parsed.package.metadata.semio.playground[0].engines);expect(row!.ports).toEqual(parsed.package.metadata.semio.playground[0].ports);
});


test("pure session file DATA carries its supplied catalog independently of the global projection", async () => {
  const {playgroundSessionPublicationV1,buildPlaygroundSession}=await import("../../🎮️playground/🧭️session/🟦️.ts");
  const { parseGeneratedCatalogProjectionV1 } = await import("../../📖️catalog-view/🟦️.ts");
  const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!, "session-catalog-"));
  const entry = corpus.cases.find(row => row.stage === "deployed" && row.valid)!.value;
  const projection = { entries: [entry], playgrounds: [{ variant: "portable", pluginId: entry.pluginId, aliases: [], app: "portable.drawing@1/*#editor", ports: { react: 6000, wgpu: 6100 }, examples: [], assets: [], engines: [], cratePath: entry.cratePath }] } as never;
  const output=join(root,"portable");for(const row of playgroundSessionPublicationV1("portable",projection)){const path=join(output,row.path);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,row.text);}const session=buildPlaygroundSession("portable",projection);
  const parsed = parseGeneratedCatalogProjectionV1({entries:JSON.parse(readFileSync(join(output,"🔌️plugins.json"),"utf8")),playgrounds:JSON.parse(readFileSync(join(output,"🎠️playgrounds.json"),"utf8"))});
  const oracle = new Ajv({ strict: false }).addSchema(identity).addSchema(contract).compile({ $ref: contract.$id + "#/$defs/DeployedRegistryEntryV1" });
  expect(oracle(parsed.entries[0])).toBe(true);
  expect(parsed).toEqual(projection);
  expect(session.plugins.map(row => row.pluginId)).toEqual([entry.pluginId]);
});

test("descriptor emitter product request is selected-mode DATA without a checkout binary probe",async()=>{
 const {descriptorEmitterRequestV1}=await import("@semio-tech/framework-plugin/describe/emitter/contract");for(const mode of["prototype","release"]as const){const request=descriptorEmitterRequestV1(join(process.cwd(),".fixture-products"),{version:1,mode,platform:process.platform});expect(request.path).toContain("/browser/"+mode+"/tools/descriptor-emitter/");expect(request.maximumFiles).toBe((await import("@semio-tech/process/artifacts/publication/sources/schema.json")).default.properties.maximumFiles.const);}
});


test("source deployment names remain available before compiled catalog admission", async () => {
  const {generateComponentSourceRegistry} = await import("../🟦️.ts");
  const {emitTypeScript} = await import("../../📽️projection/🟦️.ts");
  const {registryModuleDirectories} = await import("../../📖️catalog-view/🟦️.ts");
  const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"source-directories-")), manifestPath="owner/📦️packages/🦀️rust/Cargo.toml";
  mkdirSync(dirname(join(root,manifestPath)),{recursive:true});
  const cargo=corpus.source.cargo+'deployment-directory='+JSON.stringify(corpus.source.directoryName)+'\n';
  writeFileSync(join(root,manifestPath),cargo);
  const rows=generateComponentSourceRegistry(root,{packages:[{lang:"🦀️rust",manifestPath}] as never});
  const inventory=registryModuleDirectories(rows.flatMap(row => row.directoryName === undefined ? [] : [{pluginId:row.pluginId,directoryName:row.directoryName}]));
  const generated=join(root,"🤖️generated"), resolveDir=join(generated,"🧩️plugins");
  mkdirSync(resolveDir,{recursive:true});
  const source=emitTypeScript([],inventory,generated);
  const bundle=buildSync({stdin:{contents:source,loader:"ts",resolveDir},bundle:true,platform:"node",format:"esm",write:false});
  const node=spawnSync("node",["--input-type=module"],{input:bundle.outputFiles[0]!.text+'\nconsole.log(JSON.stringify({modules:COMPONENT_MODULE_DIRECTORIES,plugins:PLUGIN_BUILD_TARGETS}))',encoding:"utf8"});
  expect(node.status,node.stderr).toBe(0);
  const result=JSON.parse(node.stdout), parsed=parseToml(cargo) as any;
  expect(result.modules).toEqual([{pluginId:"portable",directoryName:parsed.package.metadata.semio["deployment-directory"]}]);
  expect(result.plugins).toEqual([]);
});

for (const row of corpus.retainedSession) test(`retained session reader ${row.id}`, async () => {
  const ts = (await import("typescript")).default;
  const { lstat, open } = await import("node:fs/promises");
  const { default: sessionSchema } = await import("../../🎮️playground/🧭️session/🧬️schema/🔣️.json");
  const { playgroundSessionPublicationV1, buildPlaygroundSession, renderPlaygroundSessionTypeScript, refreshPlaygroundSessionPublicationV1 } = await import("../../🎮️playground/🧭️session/🟦️.ts");
  const { parseDeployedRegistryEntryV1 } = await import("../🧬️schema/🟦️.ts");
  const { parseProjectedPlaygroundV1, registryModuleDirectories } = await import("../../📖️catalog-view/🟦️.ts");
  const { artifactsStorageSchema } = await import("../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts");
  const readingPath = resolve(import.meta.dirname, "../../🎮️playground/🧭️session/👓️reading/🟦️.ts");
  const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!, "retained-session-"));
  const entry = corpus.cases.find(item => item.stage === "deployed" && item.valid)!.value;
  const projection = { entries: [entry], playgrounds: [{ variant: "portable", pluginId: entry.pluginId, aliases: [], app: "portable.drawing@1/*#editor", ports: { react: 6000, wgpu: 6100 }, examples: [], assets: [], engines: [], cratePath: entry.cratePath }] } as never;
  const output = join(root, "portable");
  for (const file of playgroundSessionPublicationV1("portable", projection)) {
    const path = join(output, file.path);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, file.text + (file.path === sessionSchema.definitions.Protocol.const.files[0] ? row.sourceSuffix : ""));
  }
  const { withScriptProcessEnvelope, createScriptProcessEnvelope, createIssuedResourceControlV1 } = await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
  await withScriptProcessEnvelope(createScriptProcessEnvelope({ version: 1, owner: "discovery:session-fixture", maximumElapsedMilliseconds: 30000 }, {}, Date.now()), async invocation => {
  const workspace = "/repo";
  const ports = {
    schema: sessionSchema, publicationSchema: artifactsStorageSchema, lstat, open, join, resolve,
    parseDeployedRegistryEntryV1, parseProjectedPlaygroundV1, registryModuleDirectories, buildPlaygroundSession, renderPlaygroundSessionTypeScript,
    PLAYGROUND_SESSION_ARTIFACT_KEY: sessionSchema.definitions.Protocol.const.files[0],
    playgroundSessionsRootV1: () => root,
    readNativeCallerAuthorityV1: () => ({ repositoryRoot: workspace, original: { buildMode: "prototype" } }),
    scriptCompilerAdmissionControlV1: () => createIssuedResourceControlV1(invocation, "discovery:session-reader", 0),
    sameCallerCheckoutV1: () => true,
    checkResourceLeaseControl: () => {},
    withRepositoryCacheStoreV1: (_workspace: unknown, _partition: unknown, _invocation: unknown, phase: unknown, body: (store: unknown, phase: unknown) => Promise<unknown>) => body({ storage: {}, control: {} }, phase),
    withRepositoryArtifactV1: (_options: unknown, body: (reader: unknown) => Promise<unknown>) => body({}),
    withRepositoryArtifactTaskV1: (_reader: unknown, _invocation: unknown, body: (artifact: unknown) => Promise<unknown>) => body({ path: output, files: [...sessionSchema.definitions.Protocol.const.files], control: {}, recheck: async () => {} }),
  };
  const api = await loadProductFunctionsV1(readingPath, ["withPlaygroundSessionV1", "retainedPlaygroundSessionProjectionV1"], ports);
  const retained = await api.retainedPlaygroundSessionProjectionV1(workspace, invocation, "portable");
  expect(retained !== undefined).toBe(row.retained);
  if (row.retained) expect(retained).toEqual(projection);
  const strict = api.withPlaygroundSessionV1(workspace, invocation, "portable", async (session: unknown) => session);
  if (row.strictAccepts) await strict;
  else await expect(strict).rejects.toThrow("Session Source differs from its exact copied projection");
  const publications: unknown[] = [];
  const republished = await refreshPlaygroundSessionPublicationV1(projection, () => api.retainedPlaygroundSessionProjectionV1(workspace, invocation, "portable"), async current => { publications.push(current); });
  expect(republished).toBe(!row.retained);
  expect(publications.length).toBe(row.retained ? 0 : 1);
  const preFix = refreshPlaygroundSessionPublicationV1(projection, () => api.withPlaygroundSessionV1(workspace, invocation, "portable", async (_session: unknown, current: unknown) => current), async () => {});
  if (row.retained) expect(await preFix).toBe(false);
  else await expect(preFix).rejects.toThrow("Session Source differs");
  });
});

test("the dev playground serve command reads the retained session with the stale-tolerant reader", () => {
  const source = readFileSync(resolve(import.meta.dirname, "../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts"), "utf8");
  const guard = source.slice(source.indexOf("refreshPlaygroundSessionPublicationV1(projection"), source.indexOf("stagePlaygroundSession(workspace"));
  expect(guard).toContain("retainedPlaygroundSessionProjectionV1(");
  expect(guard).not.toContain("withPlaygroundSessionV1");
});


test("playground bootstrap reports its catalog and session boundaries", async () => {
  const ts = (await import("typescript")).default;
  const fixture = JSON.parse(readFileSync(resolve(import.meta.dirname, "./🧫️fixtures/bootstrap-progress.json"), "utf8")) as string[];
  const path = resolve(import.meta.dirname, "../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts");
  const source = ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
  const serve = source.statements.find((node): node is import("typescript").FunctionDeclaration => ts.isFunctionDeclaration(node) && node.name?.text === "serveRootPlaygroundV1")!;
  const calls: string[] = [];
  const visit = (node: import("typescript").Node) => {
    if (ts.isCallExpression(node)) {
      const name = node.expression.getText(source);
      const command = node.arguments[1], stage = node.arguments[2];
      if (name === "advanceScriptInvocation" && command && stage && ts.isStringLiteral(command) && ts.isStringLiteral(stage)) {
        if (fixture.includes(`${command.text}:${stage.text}`)) expect(ts.isAwaitExpression(node.parent)).toBe(true);
        calls.push(`${command.text}:${stage.text}`);
      }
      if (["readGeneratedCatalogProjection", "retainedPlaygroundSessionProjectionV1", "stagePlaygroundSession"].includes(name)) calls.push(name);
    }
    ts.forEachChild(node, visit);
  };
  visit(serve);
  expect(calls).toContain(fixture[0]!);
  const sessionStage = (function find(node: import("typescript").Node): import("typescript").CallExpression | undefined {
    if (ts.isCallExpression(node) && node.expression.getText(source) === "runPlaygroundStageV1" && node.arguments[1] && ts.isStringLiteral(node.arguments[1]) && node.arguments[1].text === "session") return node;
    return ts.forEachChild(node, find);
  })(serve);
  expect(sessionStage).toBeDefined();
  expect(ts.isAwaitExpression(sessionStage!.parent)).toBe(true);
  expect(sessionStage!.getStart(source)).toBeGreaterThan(source.text.indexOf('"playground:catalog-projection"', serve.getStart(source)));
  const ensure = source.statements.find((node): node is import("typescript").FunctionDeclaration => ts.isFunctionDeclaration(node) && node.name?.text === "ensurePlaygroundSessionV1")!;
  calls.length = 0;
  visit(ensure);
  expect(calls.filter(value => fixture.includes(value))).toEqual(fixture.slice(1));
  const handler = readFileSync(resolve(import.meta.dirname, "../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🏭️handlers/🟦️.ts"), "utf8");
  expect(handler).toMatch(/case "session":\s*return \{ refreshed: await playground\.ensurePlaygroundSessionV1/);
});

test("selected descriptor inspection leaves unrelated identity failures isolated",()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Test artifact directory required");
 mkdirSync(output,{recursive:true});const root=mkdtempSync(join(output,"selected-inspection-"));
 try{
  const packages=staleFixtureOwners(root);
  writeFileSync(join(root,"stale","🔣️.json"),JSON.stringify({...corpus.source.descriptor,packageId:"semio:wrong",manifest:{...corpus.source.descriptor.manifest,pluginId:"stale"},executionProtocol:{appChannelVersion:REGISTRY_HOST_APP_CHANNEL_VERSION}}));
  const report=generatePluginRegistryReport(root,{packages,staleChannel:"exclude",selectedPluginIds:["fresh"]});
  expect(report.entries.map(row=>row.pluginId)).toEqual(["fresh"]);
  expect(report.diagnostics).toEqual([]);
  expect(()=>generatePluginRegistryReport(root,{packages,staleChannel:"exclude",selectedPluginIds:["absent"]})).toThrow("Every selected catalog owner must exist");
  expect(()=>generatePluginRegistryReport(root,{packages,staleChannel:"exclude",selectedPluginIds:["fresh","fresh"]})).toThrow("Unique selected catalog owners required");
 }finally{rmSync(root,{recursive:true,force:true});}
});
