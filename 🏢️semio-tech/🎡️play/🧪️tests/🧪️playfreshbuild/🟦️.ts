import { playE2eInvocationPid } from "../../🔨️modules/🧩️runtime/🧪️e2e/🟦️.ts";
import { existsSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

/** 🧪️ Proves the fresh release contract against the language-neutral fixture, independent argument parser and the dashboard registry declarations: one build invocation, no nested build invocation, every component produced by the release build driver in a cold generation. */
export async function registerTests1(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: { playFreshBuildEnvironment: () => Readonly<Record<string, string>>; playFreshBuildArgs: (resources: { cpus: number; memoryBytes: number }) => readonly string[]; playFreshParallel: (resources: { cpus: number; memoryBytes: number }) => number; PLAY_FRESH_BUILD_TARGET: string }): Promise<void> {
  const fixture = JSON.parse(readFileSync(new URL("./🧫️fixtures/🔣️.json", import.meta.url), "utf8"));
  const require = createRequire(import.meta.url), parse = require("yargs-parser");
  const repository = new URL("../../../../", import.meta.url), read = (path: string): string => readFileSync(new URL(path, repository), "utf8");
  const { describe, expect, it } = vitest;
  describe("fresh Play release", () => {
    it("is one uncached release driver task whose jobs all finish before any component links, with the pages assembled after the driver", () => {
      const project = JSON.parse(readFileSync(new URL("../../📋️project.json", import.meta.url), "utf8")), build = project.targets[fixture.release.target];
      for (const removed of fixture.release.removedTargets) expect(project.targets[removed], removed).toBeUndefined();
      expect(build.cache).toBe(false);
      expect(build.metadata.semio.orchestrator).toBe(true);
      expect(build.options.command).toBe(fixture.release.command);
      const pipeline = build.metadata.semio.release, job = (id: string) => pipeline.jobs.find((row: any) => row.id === id);
      expect(pipeline.prerequisites).toEqual(fixture.release.prerequisites);
      expect(job("bundle").after).toEqual(fixture.release.bundleAfter);
      expect(job("bundle").after.some((name: string) => name.startsWith("components:"))).toBe(false);
      expect(pipeline.jobs.some((row: any) => row.id === "pages" || row.after.some((dependency: string) => !dependency.startsWith("job:")))).toBe(false);
      expect(pipeline.jobs.filter((row: any) => row.lane !== undefined).map((row: any) => row.id)).toEqual(fixture.release.laneJobs);
    });
    it("plans the Stdio catalog as a source-only prerequisite and budgets the selected Play release", async () => {
      const project = JSON.parse(readFileSync(new URL("../../📋️project.json", import.meta.url), "utf8"));
      const pipeline = project.targets[fixture.release.target].metadata.semio.release;
      const { root, policies, task, ...job } = fixture.release.stdioCatalogJob;
      const driver = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass";
      const driverSchema = JSON.parse(read(`${driver}/🧬️schema/🔣️.json`));
      const validate = new (require("ajv"))({ strict: false }).compile({ $ref: "#/definitions/PipelineJobV1", definitions: driverSchema.definitions });
      const declared = pipeline.jobs.filter((row: { id: string }) => row.id === job.id);
      expect(declared).toEqual([fixture.release.stdioCatalogJob]);
      expect(validate(declared[0])).toBe(true);
      expect(policies).toEqual(["process"]);
      const [{ nativeBuildPipelinePlanV1 }, { nativeBuildPrerequisiteOrderV1 }, { playRuntimeComponentIds }, { nativeReleaseWorkUnitsV1 }, { progressDeadlinePolicyV1 }] = await Promise.all([
        import(new URL("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts", repository).href),
        import(new URL(`${driver}/📋️prerequisites/🟦️.ts`, repository).href),
        import("../../🔨️modules/🧩️runtime/🟦️.ts"),
        import(new URL(`${driver}/📋️contract/🟦️.ts`, repository).href),
        import(new URL("🧰️framework/🔨️modules/🏃️process/⏱️budget/🟦️.ts", repository).href),
      ]);
      const workspace = fileURLToPath(repository);
      const { plan } = nativeBuildPipelinePlanV1(workspace, pipeline, "release", new Set(playRuntimeComponentIds()));
      expect(plan.jobs.filter((row: { id: string }) => row.id === job.id)).toEqual([{ ...job, cwd: resolve(workspace, root) }]);
      expect(nativeBuildPrerequisiteOrderV1(plan.jobs)).toContain(job.id);
      const packages = new Set(plan.passes.flatMap((pass: { packages: readonly { name: string }[] }) => pass.packages.map(row => row.name)));
      expect(fixture.release.stdioCatalogConsumers.every((name: string) => packages.has(name))).toBe(true);
      const units = nativeReleaseWorkUnitsV1(plan);
      expect(new (require("ajv"))().validate(driverSchema.definitions.ReleaseWorkUnitsV1, units)).toBe(true);
      expect(units).toBe(plan.passes.flatMap((pass: { packages: readonly unknown[] }) => pass.packages).length + pipeline.jobs.length);
      expect(progressDeadlinePolicyV1("native-release", units, {}).maximumMilliseconds).toBeGreaterThanOrEqual(fixture.driver.minimumReleaseDeadlineMilliseconds);
    }, 90_000);
    it("refuses stale catalog owners in the release gate instead of rewriting the catalog during a build", () => {
      const ts = require("typescript");
      const text = readFileSync(new URL("../../🔨️modules/📦️site/🟦️.ts", import.meta.url), "utf8"), source = ts.createSourceFile("script.ts", text, ts.ScriptTarget.Latest, true);
      const calls: any[] = [];
      const visit = (node: any): void => { if (ts.isCallExpression(node)) calls.push(node); ts.forEachChild(node, visit); };
      visit(source);
      expect(calls.find(node => node.expression.getText(source) === "renderCatalogFiles")?.arguments[2]?.text).toBe(fixture.catalogAdmission);
      expect(calls.some(node => node.expression.getText(source).includes("GenerateScript"))).toBe(false);
      const project = JSON.parse(readFileSync(new URL("../../📋️project.json", import.meta.url), "utf8"));
      expect(project.targets[fixture.release.verifyTarget].options.command).toBe(fixture.release.verifyCommand);
    });
    it("is exactly one selected-backend invocation of the complete release graph", () => {
      const resources = { cpus: fixture.buildMachine.cpus, memoryBytes: fixture.buildMachine.memoryGiB * 1024 ** 3 }, args = dependencies.playFreshBuildArgs(resources);
      for (const file of fixture.retiredLaunchFiles) expect(existsSync(new URL(file, repository)), file).toBe(false);
      const dashboard = fixture.dashboard, registry = JSON.parse(read(dashboard.registryProject)).metadata.semio.dashboard, choice = (parameters: any[], id: string, value: string) => parameters.find((parameter: any) => parameter.id === id).values.find((known: any) => known.id === value);
      const ship = choice(registry.parameters, dashboard.ship.buildMode, dashboard.ship.buildModeValue), skipAll = choice(registry.parameters, dashboard.ship.cache, dashboard.ship.cacheValue);
      const generation = choice(JSON.parse(read(dashboard.playBuildProject)).targets[fixture.release.target].metadata.semio.dashboard.parameters, dashboard.parameter, dashboard.value);
      expect(skipAll.buildFlags).toEqual(args.filter(argument => argument.startsWith("--skip-")));
      expect(ship.buildFlags).toEqual(skipAll.buildFlags);
      expect({ ...ship.env, ...generation.env }).toEqual(Object.fromEntries(Object.entries(dependencies.playFreshBuildEnvironment()).filter(([name]) => name !== "SEMIO_BUILD_TERMINAL")));
      const parsed = parse(args, { boolean: ["skip-cache", "skip-remote-cache"] });
      expect(parsed._).toEqual(["run", fixture.target]);
      expect(dependencies.PLAY_FRESH_BUILD_TARGET).toBe(fixture.target);
      expect(parsed["skip-cache"]).toBe(true);
      expect(parsed.output).toBe("stream");
      expect(args).toEqual(fixture.arguments);
      expect(parsed["skip-remote-cache"]).toBe(true);
      expect(parsed.excludeTaskDependencies).toBeUndefined();
      const project = JSON.parse(readFileSync(new URL("../../📋️project.json", import.meta.url), "utf8"));
      expect(Object.values(project.targets).filter((target: any) => / nx(?:\.js)? (?:run|run-many) /u.test(String(target.options?.command ?? "")))).toEqual([]);
      expect(["📜️script.ts", "🟦️.ts"].some((name) => readFileSync(new URL(`../../🔨️modules/📦️site/${name}`, import.meta.url), "utf8").includes("runOwnedNxInvocationV1")), "the site script never starts a nested backend invocation").toBe(false);
    });
    it("selects a cold release driver generation and bypasses cache reads", () => {
      expect(dependencies.playFreshBuildEnvironment()).toEqual(fixture.environment);
      expect(dependencies.playFreshBuildEnvironment()[fixture.driver.generationEnvironment]).toBe("fresh");
      const driver = JSON.parse(read("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧬️schema/🔣️.json")).definitions.Policy.const;
      expect(driver.generationEnvironment).toBe(fixture.driver.generationEnvironment);
      expect(driver.generations).toContain("fresh");
      expect(driver.generationPrefix).toBe(fixture.driver.generationPrefix);
      expect(driver.stores).toEqual(fixture.driver.stores);
    });
    it("keeps the workspace release driver, which no task deadline wraps, beside the play driver", () => {
      const root = JSON.parse(read("📋️project.json")), release = root.targets[fixture.driver.target];
      expect(release?.cache).toBe(false);
      expect(release?.options?.command).toBe(fixture.driver.command);
      expect(release?.metadata?.semio?.orchestrator).toBe(true);
      expect(Array.isArray(release?.metadata?.semio?.release?.jobs)).toBe(true);
    });
    it("routes every release driver through the repository compiler store owner and selects its cold generation by the driver's own variable", () => {
      const ts = require("typescript");
      const ownerModule = ts.createSourceFile(fixture.driver.ownerModule, read(fixture.driver.ownerModule), ts.ScriptTarget.Latest, true);
      const isExportedOwner = (node: any): boolean => ts.isFunctionDeclaration(node) && node.name?.text === fixture.driver.owner && node.modifiers?.some((modifier: any) => modifier.kind === ts.SyntaxKind.ExportKeyword) === true;
      expect(ownerModule.statements.some(isExportedOwner)).toBe(true);
      for (const caller of fixture.driver.callers) {
        const text = read(caller), source = ts.createSourceFile(caller, text, ts.ScriptTarget.Latest, true), calls: any[] = [], names = new Set<string>();
        const visit = (node: any): void => { if (ts.isIdentifier(node)) names.add(node.text); if (ts.isCallExpression(node) && node.expression.getText(source) === fixture.driver.owner) calls.push(node); ts.forEachChild(node, visit); };
        visit(source);
        expect(names.has(fixture.driver.bypass), caller).toBe(false);
        expect(calls, caller).toHaveLength(1);
        const options = calls[0].arguments[2];
        expect(ts.isObjectLiteralExpression(options), caller).toBe(true);
        expect(options.properties.map((property: any) => property.name.getText(source)).filter((name: string) => fixture.driver.ownerArguments.includes(name)).sort(), caller).toEqual([...fixture.driver.ownerArguments].sort());
      }
      const generation = JSON.parse(read("📋️project.json")).targets[fixture.driver.target].metadata.semio.dashboard.parameters.find((parameter: any) => parameter.id === fixture.dashboard.parameter).values.find((value: any) => value.id === fixture.dashboard.value);
      expect(generation.env).toEqual({ [fixture.driver.generationEnvironment]: "fresh" });
    });
    it("bounds parallel build tasks by cores and by memory", () => {
      for (const row of fixture.parallelRows) {
        const resources = { cpus: row.cpus, memoryBytes: row.memoryGiB * 1024 ** 3 };
        expect(dependencies.playFreshParallel(resources)).toBe(row.parallel);
        expect(parse(dependencies.playFreshBuildArgs(resources)).parallel).toBe(row.parallel);
      }
    });
    it("requires the shared backend-neutral E2E invocation identity", () => {
      const validate = new (require("ajv"))().compile(fixture.invocationPidSchema);
      for (const row of fixture.invocationPidRows) {
        const environment = row.value === null ? {} : { [fixture.invocationPidEnvironment]: row.value };
        const admitted = validate(row.value) && Number.isSafeInteger(Number(row.value));
        expect(admitted ? Number(row.value) : null).toBe(row.expected);
        if (row.expected === null) expect(() => playE2eInvocationPid(environment)).toThrow();
        else expect(playE2eInvocationPid(environment)).toBe(row.expected);
      }
    });
    it("keeps Play and Pets development manifests independent of runner settings", () => {
      for (const path of fixture.developmentProjects) {
        const project = JSON.parse(read(path));
        for (const target of Object.values(project.targets) as any[]) {
          expect(Object.keys(target.options?.env ?? {}).filter(name => name.startsWith("NX_")), path).toEqual([]);
        }
      }
    });
    it("takes its Vite cache from the bounded product store the Vite owner issues, never from a caller-chosen directory", async () => {
      const ts = require("typescript"), text = read(fixture.vite.config), source = ts.createSourceFile("config.ts", text, ts.ScriptTarget.Latest, true), calls: any[] = [];
      const visit = (node: any): void => { if (ts.isCallExpression(node) && node.expression.getText(source) === fixture.vite.owner) calls.push(node); ts.forEachChild(node, visit); };
      visit(source);
      expect(calls).toHaveLength(1);
      expect(calls[0].arguments.map((argument: any) => argument.getText(source))[0]).toBe(fixture.vite.workspaceArgument);
      expect(calls[0].arguments).toHaveLength(2);
      const { viteCacheDirectory } = await import(new URL(fixture.vite.module, repository).href), { repositoryCacheBudgetV1 } = await import(new URL(fixture.vite.budgetModule, repository).href);
      const root = resolve(new URL(".", repository).pathname), issued = join(repositoryCacheBudgetV1(root).partitions.products.directory, ...fixture.vite.issued);
      for (const mode of fixture.vite.modes) expect(viteCacheDirectory(root, { SEMIO_BUILD_MODE: mode, SEMIO_VITE_CACHE_DIRECTORY: issued })).toBe(issued);
      expect(() => viteCacheDirectory(root, { SEMIO_BUILD_MODE: "release" })).toThrow(fixture.vite.unissued);
      expect(() => viteCacheDirectory(root, { SEMIO_BUILD_MODE: "release", SEMIO_VITE_CACHE_DIRECTORY: resolve("shared-vite") })).toThrow();
      expect(() => viteCacheDirectory(root, { SEMIO_BUILD_MODE: "ship", SEMIO_VITE_CACHE_DIRECTORY: issued })).toThrow();
    });
  });
}
