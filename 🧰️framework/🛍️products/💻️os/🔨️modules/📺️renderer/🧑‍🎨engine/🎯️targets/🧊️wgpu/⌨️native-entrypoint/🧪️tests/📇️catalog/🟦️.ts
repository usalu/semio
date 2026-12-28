import { test, expect } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

test("native publication and launch select the admitted variant and executable", async () => {
  const workspace = process.env.SEMIO_WORKSPACE_ROOT ?? process.cwd();
  const require = createRequire(import.meta.url), ts = require("typescript");
  const {repoTestArtifactEnvironment} = await import(pathToFileURL(join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🧪️test-output/🟦️.ts")).href);
  const artifactDirectory = process.env.SEMIO_TEST_ARTIFACT_DIR ?? repoTestArtifactEnvironment(workspace, "native-entrypoint-catalog").SEMIO_TEST_ARTIFACT_DIR!;
  const root = mkdtempSync(join(artifactDirectory, "native-session-catalog-"));
  const put = (path: string, value: unknown) => {
    mkdirSync(dirname(join(root,path)), {recursive:true});
    writeFileSync(join(root,path), JSON.stringify(value));
  };
  const corpus = JSON.parse(readFileSync(join(import.meta.dir, "../../../../../🧪️tests/🧫️fixtures/🧊️wgpu/⌨️native-entrypoint/📇️catalog/🔣️.json"), "utf8"));
  const registry = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry";
  const scoped = registry + "/dist/sessions/" + corpus.variant;
  const native = resolve(import.meta.dir, "../..");
  const {readGeneratedCatalogProjection} = await import(pathToFileURL(join(workspace, registry, "📖️catalog-view/🟦️.ts")).href);
  const launch = await import(pathToFileURL(join(native, "🎟️launch/🟦️.ts")).href);
  const nativeLaunchDeclaration = JSON.parse(readFileSync(join(native,"🎟️launch/🔣️.json"), "utf8"));
  const {withScriptProcessEnvelope, createScriptProcessEnvelope} = await import(pathToFileURL(join(workspace, "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts")).href);
  put(registry + "/🤖️generated/🔌️plugins.json", []);
  put(registry + "/🤖️generated/🎠️playgrounds.json", []);
  put(scoped + "/🔌️plugins.json", [corpus.entry]);
  put(scoped + "/🎠️playgrounds.json", [corpus.playground]);
  put(scoped + "/📇️catalog.json", {version:1,entries:[corpus.entry],playgrounds:[corpus.playground],sources:[],catalogPlaygrounds:[],diagnostics:[]});

  const signal = new AbortController().signal;
  const publicationControl = {signal};
  const runtimeControl = {signal};
  const rendererControl = {signal};
  const scopedProjection = () => readGeneratedCatalogProjection(join(root,scoped));
  let published: unknown[] = [], launched: unknown[] = [], renderer: unknown[] = [];
  let configuredHost: string | undefined;
  const proofPin = "0123456789abcdef".repeat(4);
  const dependencies = {
    ...launch, nativeLaunchDeclaration, join, resolve, readFileSync, process, console,
    BundleScript: class { repoRoot = root; invocation = undefined; },
    existsSync: () => true,
    nativeRuntimeDirectory: () => join(root, "runtime"),
    readNativeCallerAuthorityV1: () => ({original:{buildMode:corpus.renderer.mode}, repositoryRoot:root}),
    createRequestedIssuedResourceControlV1: (control: unknown) => control,
    scriptCompilerAdmissionControlV1: () => publicationControl,
    readPlaygroundSessionV1: async (workspace: string, _invocation: unknown, variant: string) => {
      expect(workspace).toBe(root);
      expect(variant).toBe(corpus.variant);
      const projection = scopedProjection();
      return { session: { variant, plugins: projection.entries.map((row: { pluginId: string; consumes: string[] }) => ({ pluginId: row.pluginId, consumes: row.consumes })) }, projection };
    },
    withPlaygroundSessionV1: async (_workspace: string, _invocation: unknown, variant: string, body: Function) => {
      const projection = scopedProjection();
      const plugins = projection.entries.map((row: {pluginId:string}) => ({pluginId:row.pluginId}));
      return body({variant,plugins},projection,publicationControl);
    },
    publishNativePlaygroundRuntimeV1: async (...args: unknown[]) => { published = args; },
    withNativeRuntimeV1: async (_workspace: string, _invocation: unknown, _variant: string, control: unknown, body: Function) => {
      expect(control).toBe(publicationControl);
      return body(join(root,"runtime"), {variant:corpus.variant,profile:corpus.renderer.mode,modules:[{pluginId:corpus.variant,wasmSha256:proofPin}]}, runtimeControl);
    },
    playgroundNativeHostArtifactV1: () => configuredHost,
    withNativeRendererBinaryV1: async (packageRoot: string, mode: string, cwd: string, invocation: unknown, control: unknown, body: Function) => {
      renderer = [packageRoot, mode, cwd, invocation, control];
      await body(join(root, corpus.renderer.binary[process.platform === "win32" ? "windows" : "posix"]), rendererControl);
    },
    runNativeSession: async (...args: unknown[]) => { launched = args; },
  };
  const load = (file: string, names: string[], entry: string) => {
    const source = ts.createSourceFile(file, readFileSync(file,"utf8"), ts.ScriptTarget.Latest,true);
    const declarations = names.map(name => {
      const statement = source.statements.find((node: any) => node.name?.text === name ||
        node.declarationList?.declarations.some((row: any) => row.name?.text === name));
      if (!statement) throw Error("Missing native runner declaration " + name);
      return statement.getText(source).replace(/^export /u,"");
    }).join("\n");
    const {outputText} = ts.transpileModule(declarations, {compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}});
    return new Function(...Object.keys(dependencies),outputText + "\nreturn " + entry)(...Object.values(dependencies));
  };
  const Publish = load(join(native,"📦️modules/📜️script.ts"), ["PublishScript"],"PublishScript");
  const run = load(join(native,"🟦️.ts"), ["DRAW_RASTER_PROOF_FLAG","nativeDrawRosterProofPin","BOOT_AXIS_FLAGS","selection","runRunScript"],"runRunScript");
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:native-catalog",maximumElapsedMilliseconds:5000},{},Date.now()), async invocation => {
    const publish = new Publish();
    publish.invocation = invocation;
    await publish.run([corpus.variant, corpus.renderer.mode]);
    expect(published.slice(0, 3)).toEqual([root, invocation, corpus.variant]);
    expect(published[3]).toBeInstanceOf(AbortSignal);

    const args = [corpus.variant, corpus.renderer.mode, ...corpus.nativeArgs];
    await run({root:native,repoRoot:root,invocation}, args);
    expect(renderer).toEqual([resolve(native,"../📦️packages/🦀️rust"), corpus.renderer.mode, root, invocation, runtimeControl]);
    expect(launched[0]).toBe(join(root,corpus.renderer.binary[process.platform === "win32" ? "windows" : "posix"]));
    expect(launched[5]).toBe(rendererControl);
    const environment = launched[2] as Record<string,string>;
    expect(JSON.parse(environment.SEMIO_NATIVE_LAUNCH_ADMISSION).scriptOwner).toBe("fixture:native-catalog");
    expect(environment.SEMIO_PLUGIN_MODULES).toBe(join(root,"runtime"));
    expect(launched[1]).toEqual(["--plugin",corpus.variant,"--example","demo","--app",corpus.playground.app,"--brand",corpus.playground.brand,"--smoke"]);

    configuredHost = join(root,corpus.renderer.configured);
    renderer = [];
    await run({root:native,repoRoot:root,invocation}, args);
    expect(renderer).toEqual([]);
    expect(launched[0]).toBe(configuredHost);
    expect(launched[5]).toBe(runtimeControl);

    const viewer = "s.draw.drawing@1/*#viewer";
    await run({root:native,repoRoot:root,invocation}, [...args, "--draw-authored-raster", "--app", viewer]);
    expect((launched[2] as Record<string,string>).SEMIO_DRAW_AUTHORED_RASTER_SHA256).toBe(proofPin);
    expect(launched[1]).toEqual(["--plugin",corpus.variant,"--example","demo","--app",viewer,"--brand",corpus.playground.brand,"--smoke"]);
    await expect(run({root:native,repoRoot:root,invocation}, [...args, "--draw-authored-raster", "--draw-authored-raster"])).rejects.toThrow("one explicit Draw selection");

  });
});


test("native Draw roster proof is bound to the held artifact", () => {
  const ts = createRequire(import.meta.url)("typescript");
  const file = resolve(import.meta.dir, "../../🟦️.ts");
  const source = ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true);
  const production = source.statements.find((node: any) => node.name?.text === "nativeDrawRosterProofPin");
  if (!production) throw Error("Native Draw roster proof owner required");
  const code = ts.transpileModule(production.getText(source).replace(/^export /u, ""), {compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
  const pin = new Function(code + "\nreturn nativeDrawRosterProofPin")();
  const cases = JSON.parse(readFileSync(join(import.meta.dir, "🔣️draw-roster-launch.json"), "utf8"));
  for (const row of cases) {
    const run = () => pin(row.requested, row.variant, row.profile, row.runtime);
    if (row.outcome === "refused") expect(run).toThrow();
    else expect(run() ?? null, row.case).toBe(row.outcome);
  }
});
