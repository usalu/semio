/** 🚀️ Contract of the release job wiring: gated jobs are nodes, ungated prerequisites key their gated dependents, a retry after a late failure runs only what changed.
 * @see ../🧬️schema/🔣️.json
 * @see ./🐍️oracle/🐍️.py */
import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { RELEASE_JOB_OUTPUTS_V1, releaseNodeSpecsV1, releaseSourceDigestV1, withReleaseJobPhasesV1, type ReleaseJobV1 } from "../🟦️.ts";
import type { PhaseStoreV1 } from "../../../🟦️.ts";
import { measureOutputMembersV1, sha256HexV1 } from "../../🟦️.ts";

const oracle = fileURLToPath(new URL("./🐍️oracle/🐍️.py", import.meta.url));
const python = (input: unknown, mode = "--stdin"): any => { const result = spawnSync(process.env.SEMIO_TEST_PYTHON_BINARY ?? "python3", ["-I", oracle, mode], { input: JSON.stringify(input), encoding: "utf8", maxBuffer: 1 << 26 }); expect(result.status, result.stderr).toBe(0); return JSON.parse(result.stdout); };
const job = (id: string, after: string[] = [], cwd = `/r/${id}`): ReleaseJobV1 => ({ id, cwd, command: ["repo", id], after, profile: "release", target: "host", workerProtocol: "exclusive" });
const pipeline = [job("font-assets"), job("fonts", ["job:font-assets"]), job("support", ["job:fonts"]), job("flow-wasm", ["job:support"]), job("surface-wasm"), job("editor-wasm"), job("graph-wasm"), job("puzzle-wasm"), job("map-tiles"), job("bundle", ["job:flow-wasm", "job:surface-wasm", "job:editor-wasm", "job:graph-wasm", "job:puzzle-wasm", "job:map-tiles"])];

test("the declared outputs are the stable store artifacts, resolved below the output root", () => {
  expect(RELEASE_JOB_OUTPUTS_V1).toEqual({ "flow-wasm": ["browser/release/flow"] });
});

test("the node specs equal the Python model on named and generated pipelines", () => {
  const cases = [{ jobs: pipeline, outputs: RELEASE_JOB_OUTPUTS_V1 }, { jobs: pipeline, outputs: { bundle: ["x"], fonts: ["y"] } }, { jobs: pipeline, outputs: {} }];
  for (let seed = 1; seed <= 200; seed++) {
    let state = seed; const next = (n: number) => (state = (state * 1103515245 + 12345) % 2147483648) % n;
    const ids = Array.from({ length: 2 + next(8) }, (_, index) => `j${index}`);
    const jobs = ids.map((id, index) => job(id, ids.slice(0, index).filter(() => next(3) === 0).map(other => `job:${other}`)));
    cases.push({ jobs, outputs: Object.fromEntries(ids.filter(() => next(2) === 0).map(id => [id, ["o"]])) });
  }
  const expected = python(cases);
  cases.forEach((one, index) => expect(releaseNodeSpecsV1(one.jobs, one.outputs).map(({ id, after, roots }) => ({ id, after, roots }))).toEqual(expected[index]));
  expect(expected[0].find((row: any) => row.id === "flow-wasm").roots).toEqual(["/r/flow-wasm", "/r/font-assets", "/r/fonts", "/r/support"]);
  expect(expected[2]).toEqual([]);
});

const memoryStore = (): PhaseStoreV1 => {
  const receipts = new Map<string, string>(), outputs = new Map<string, Uint8Array>();
  return { readReceipt: async phase => receipts.get(phase) ?? null, readOutput: async phase => outputs.get(phase) ?? null, writeReceipt: async (phase, text, output) => { receipts.set(phase, text); outputs.set(phase, output); }, withLease: work => work() };
};

test("jobs are witnessed where they publish: below the output root, never the lane, equal to the Python measurement", async () => {
  const root = mkdtempSync(join(tmpdir(), "release-jobs-")), lane = join(root, "lane"), state = join(root, "state"), store = memoryStore(), source = (outputRoot: string) => ({ jobs: pipeline.map(row => ({ ...row, cwd: join(lane, row.id) })), store, generationId: "g1", toolchain: "tc", lockfileSha256: "a".repeat(64), sourceDigest: () => "v1", outputRoot });
  try {
    mkdirSync(lane, { recursive: true }); mkdirSync(join(state, "b"), { recursive: true }); symlinkSync(join(state, "b"), join(lane, ".cache"));
    const run = async (write: boolean, outputRoot = join(lane, ".cache")) => {
      const ran: string[] = [];
      await withReleaseJobPhasesV1(source(outputRoot), async phases => {
        const row = source(outputRoot).jobs.find(candidate => candidate.id === "flow-wasm")!, decision = await phases!.begin(row);
        if (decision.reused) return;
        ran.push(row.id);
        if (write) { mkdirSync(join(state, "b/browser/release/flow/sub"), { recursive: true }); writeFileSync(join(state, "b/browser/release/flow/a.wasm"), "wasm"); writeFileSync(join(state, "b/browser/release/flow/sub/b.js"), "js"); }
        await decision.settle();
      });
      return ran;
    };
    await expect(run(false)).rejects.toThrow("Job output members missing: flow-wasm");
    expect(await run(true)).toEqual(["flow-wasm"]);
    expect(await run(false)).toEqual([]);
    const measured = await measureOutputMembersV1(join(state, "b"), ["browser/release/flow"], async path => sha256HexV1(await readFile(path)));
    expect(JSON.parse(new TextDecoder().decode(measured!))).toEqual(python({ root: join(state, "b"), members: ["browser/release/flow"] }, "--measure"));
    expect(await measureOutputMembersV1(join(state, "b"), ["browser/release/flow", "browser/release/absent"], async () => "")).toBeNull();
    symlinkSync(join(state, "b/browser/release/flow/a.wasm"), join(state, "b/browser/release/link"));
    expect(await measureOutputMembersV1(join(state, "b"), ["browser/release/link"], async () => "")).toBeNull();
    expect(python({ root: join(state, "b"), members: ["browser/release/link"] }, "--measure")).toBeNull();
    mkdirSync(join(state, "b/browser/release/empty"));
    expect(await measureOutputMembersV1(join(state, "b"), ["browser/release/empty"], async () => "")).toBeNull();
    await expect(run(false, join(lane, "elsewhere"))).rejects.toThrow("Job output members missing: flow-wasm");
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("a pipeline without declared outputs gets no hook", async () => {
  expect(await withReleaseJobPhasesV1({ jobs: [job("a")], store: memoryStore(), generationId: "g", toolchain: "t", lockfileSha256: "l", sourceDigest: () => "d", outputs: {} }, async phases => phases)).toBeUndefined();
});

test("build output never keys a job source digest", () => {
  const root = mkdtempSync(join(tmpdir(), "release-digest-"));
  try {
    mkdirSync(join(root, "src"), { recursive: true }); writeFileSync(join(root, "src/a.rs"), "x");
    const before = releaseSourceDigestV1([root]);
    mkdirSync(join(root, "dist/wasm/release"), { recursive: true }); writeFileSync(join(root, "dist/wasm/release/out.wasm"), "y");
    expect(releaseSourceDigestV1([root])).toBe(before);
    writeFileSync(join(root, "src/a.rs"), "xx");
    expect(releaseSourceDigestV1([root])).not.toBe(before);
  } finally { rmSync(root, { recursive: true, force: true }); }
});
