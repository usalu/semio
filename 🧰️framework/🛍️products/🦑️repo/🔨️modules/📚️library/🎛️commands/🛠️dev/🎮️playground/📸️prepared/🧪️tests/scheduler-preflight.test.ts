import {expect, test} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import ts from "typescript";
import fixture from "./scheduler-preflight.json" with {type:"json"};

test("XLSX checks scheduler compatibility and stages Office before rendering", async () => {
  const source = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
  const file = ts.createSourceFile("prepared.ts", source, ts.ScriptTarget.Latest, true);
  let launch: ts.VariableDeclaration | undefined;
  const visit = (node: ts.Node) => {
    if (ts.isVariableDeclaration(node) && node.name.getText(file) === "launch") launch = node;
    ts.forEachChild(node, visit);
  };
  visit(file);
  if (!launch?.initializer) throw Error("The playground preparation launcher is missing");
  const text = launch.initializer.getText(file)
    .replace(/await import\("[^"]*engines\/📸️prepared\/🟦️.ts"\)/u, "await Promise.resolve(rendererPorts)");
  const code = ts.transpileModule("return (" + text + ");", {
    compilerOptions: {target: ts.ScriptTarget.ES2022},
  }).outputText;

  const db = new Database(":memory:");
  try {
    for (const row of fixture) {
      const events: string[] = [];
      const stop = Error("stop");
      const cut = {sourceRoot: "/cut"};
      const invocation = {}, control = {}, proof = {};
      const environment = {SEMIO_BUILD_MODE: "prototype"};
      const selected = ["space", "stdio", "stdio-office"];
      const bindings = {
        workspace: "/live", invocation, rendererEngines: {},
        request: {profile: "prototype", variant: "s", sourceCutComponent: "xlsx"},
        process: {env: {}},
        scriptInvocationEnvironment: () => environment,
        withPreparedPlaygroundProductsV1: async (
          _workspace: unknown, _invocation: unknown, _control: unknown, body: () => Promise<void>,
        ) => body(),
        requirePreparedComponentCutV1: () => events.push("proof"),
        preflightOwnedPlaygroundSourceOverlayV1: async () => events.push("overlay"),
        requireNativeBuildSchedulerCompatibilityV1: (options: unknown) => {
          events.push("scheduler");
          expect(options).toEqual({cwd: "/cut", originCwd: "/live", schedulerFromPreparedCut: true, environment});
          if (!row.compatible) throw stop;
        },
        emitterPin: undefined,
        verifyRetainedEmitter: false,
        emitterSelection: undefined,
        wgpu: undefined,
        descriptorEmitterPreparedSelectionV1: () => undefined,
        join,
        SupportScript: class {
          async runWithPreparedComponentCutV1() {}
        },
        playgroundComponentClosureV1: () => new Set(["space", "stdio"]),
        repositoryCargoNetworkV1: () => ({}),
        buildComponentClosureV1: async (_workspace: unknown, ids: Set<string>) => {
          events.push("components");
          expect([...ids]).toEqual(selected);
          return {failed: row.failed ? ["stdio-office"] : []};
        },
        preparedBootCompleteV1: () => true,
        rendererPorts: {
          buildPreparedRendererEnginesV1: async () => {
            events.push("renderer");
            throw stop;
          },
        },
        workStarted: false,
      };
      const run = new Function(...Object.keys(bindings), code)(...Object.values(bindings));
      const result = run(cut, control, proof, "catalog", new Set(selected));
      if (row.failed) await expect(result).rejects.toThrow("Complete s held boot driver required");
      else await expect(result).rejects.toBe(stop);
      expect(events).toEqual(row.events);
      const oracle = db.query("select case when ? and not ? then 1 else 0 end as built")
        .get(row.compatible, row.failed) as {built: number};
      expect(events.includes("renderer")).toBe(Boolean(oracle.built));
    }
  } finally {
    db.close();
  }
});
