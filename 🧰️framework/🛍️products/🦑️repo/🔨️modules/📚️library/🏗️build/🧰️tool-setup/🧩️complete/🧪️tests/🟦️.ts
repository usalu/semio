import {expect, test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import bootstrap from "../../../../../🔩️native/🥾️bootstrap/🧬️schema/🔣️.json" with {type: "json"};
import {TOOL_SETUP_V1, setupToolsV1, toolRowV1, verifyToolV1, type ToolContextV1} from "../../🟦️.ts";
import {toolchainMissingV1, toolchainQueriesV1, toolchainRequirementsV1, type ToolCompleteResultsV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type: "json"};

const spec = toolRowV1("rust").complete!;

test("the toolchain completeness verdict follows the shared vectors", () => {
  for (const row of vectors.cases) expect(toolchainMissingV1(spec, row.manifest, row.results as ToolCompleteResultsV1), row.name).toEqual(row.missing);
});

test("an independent TOML reader reaches the same verdicts", () => {
  const python = testPythonV1();
  expect(python, "a Python 3.11 interpreter is required for the independent implementation").not.toBeNull();
  const run = spawnSync(python!, ["-I", join(import.meta.dir, "🐍️.py")], {input: JSON.stringify({spec, cases: vectors.cases}), encoding: "utf8"});
  expect(run.status, run.stderr).toBe(0);
  expect(JSON.parse(run.stdout)).toEqual(vectors.cases.map(row => row.missing));
});

test("the requirements of this repository's manifest are its pinned components and targets", async () => {
  const manifest = await Bun.file(join(import.meta.dir, "../../../../../../../../../rust-toolchain.toml")).text();
  const parsed = Bun.TOML.parse(manifest) as {toolchain: {components?: string[]; targets?: string[]}};
  expect(toolchainRequirementsV1(manifest)).toEqual({components: parsed.toolchain.components ?? [], targets: parsed.toolchain.targets ?? []});
});

test("queries name the pinned toolchain and every required program", () => {
  const queries = toolchainQueriesV1(spec, "nightly-2026-07-20");
  expect(queries.programs.map(row => row.program)).toEqual(["cargo", "rustc", "rustdoc"]);
  expect(queries.programs[0]!.arguments).toEqual(["run", "nightly-2026-07-20", "cargo", "--version"]);
  expect(queries.components).toContain("nightly-2026-07-20");
  expect(queries.targets).toContain("nightly-2026-07-20");
});

test("setup and verification require the same programs", () => {
  expect(bootstrap.definitions.RustupInstallation.const.requiredPrograms.split(" ")).toEqual([...spec.programs]);
  expect(TOOL_SETUP_V1.tools.filter(row => row.complete !== undefined).map(row => row.id)).toEqual(["rust"]);
});

const manifest = '[toolchain]\nchannel = "nightly-2026-07-20"\ncomponents = ["rust-src", "clippy"]\ntargets = ["wasm32-wasip2"]\n';
const host = "aarch64-apple-darwin";

function machine(state: {broken: boolean; targets: string[]}): {context: ToolContextV1; asked: string[][]} {
  const asked: string[][] = [];
  const context: ToolContextV1 = {
    root: "/repo", toolsRoot: "/tools", platform: "darwin", environment: {SEMIO_LANGUAGE: "en"}, home: "/home",
    read: () => manifest, exists: path => path === "/home/.cargo/bin/rustup", list: () => [], resolvePackage: () => "",
    capture: async (_command, args) => {
      asked.push([...args]);
      const [verb, pin, program] = args;
      if (verb === "show") return "nightly-2026-07-20-" + host + " (overridden by '/repo/rust-toolchain.toml')\n";
      if (verb === "run") {
        if (state.broken) throw new Error("error: the '" + program + "' binary is not applicable to the '" + pin + "' toolchain");
        return program + " 1.99.0-nightly (abc 2026-07-19)\n";
      }
      if (verb === "component") return "clippy-" + host + "\nrust-src\n";
      return host + "\n" + state.targets.join("\n") + "\n";
    },
    provisioned: () => undefined,
    hook: async () => ({found: null, location: null}),
  };
  return {context, asked};
}

test("a half-installed pinned toolchain is no longer reported as matching its pin", async () => {
  const row = toolRowV1("rust"), state = {broken: true, targets: ["wasm32-wasip2"]}, {context, asked} = machine(state);
  const report = await verifyToolV1(row, context, AbortSignal.timeout(5000));
  expect(report.status).toBe("missing");
  expect(report.found).toBe("nightly-2026-07-20");
  expect(report.message).toContain("program:cargo, program:rustc, program:rustdoc");
  expect(asked.some(args => args.join(" ") === "run nightly-2026-07-20 cargo --version")).toBe(true);
  state.broken = false;
  expect((await verifyToolV1(row, context, AbortSignal.timeout(5000))).status).toBe("ok");
  state.targets = [];
  const lacking = await verifyToolV1(row, context, AbortSignal.timeout(5000));
  expect(lacking.status).toBe("missing");
  expect(lacking.message).toContain("target:wasm32-wasip2");
  expect(await verifyToolV1(row, {...context, environment: {SEMIO_LANGUAGE: "de"}}, AbortSignal.timeout(5000)).then(report => report.message)).toContain("unvollständig");
});

test("setup repairs a half-installed pinned toolchain and verifies it complete", async () => {
  const state = {broken: true, targets: ["wasm32-wasip2"]}, {context} = machine(state), lines: string[] = [], installed: string[] = [];
  const reports = await setupToolsV1([toolRowV1("rust")], context, async (row, pin) => { installed.push(row.id + " " + pin); state.broken = false; }, AbortSignal.timeout(5000), line => lines.push(line));
  expect(installed).toEqual(["rust nightly-2026-07-20"]);
  expect(reports.map(report => report.status)).toEqual(["ok"]);
  expect(lines.some(line => line.includes("program:cargo"))).toBe(false);
});

test("setup fails when the repaired toolchain is still incomplete", async () => {
  const state = {broken: true, targets: ["wasm32-wasip2"]}, {context} = machine(state);
  await expect(setupToolsV1([toolRowV1("rust")], context, async () => undefined, AbortSignal.timeout(5000), () => undefined)).rejects.toThrow(/program:cargo/u);
});
