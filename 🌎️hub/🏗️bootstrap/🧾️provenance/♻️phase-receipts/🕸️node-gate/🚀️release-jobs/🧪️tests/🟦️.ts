/** 🚀️ Contract of the release job wiring: gated jobs are nodes, ungated prerequisites key their gated dependents, a retry after a late failure runs only what changed.
 * @see ../🧬️schema/🔣️.json
 * @see ./🐍️oracle/🐍️.py */
import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, utimesSync, writeFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { RELEASE_JOB_OUTPUTS_V1, releaseNodeSpecsV1, releaseSourceDigestV1, releaseJobSourceDigestV1, withReleaseJobPhasesV1, type ReleaseJobShareV1, type ReleaseJobV1 } from "../🟦️.ts";
import type { PhaseStoreV1 } from "../../../🟦️.ts";
import {captureCheckoutSnapshotV1,requireCheckoutSnapshotRootV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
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

test("release receipts hash the actual job checkout under an authenticated nested source cut",async()=>{
 const base=mkdtempSync(join(tmpdir(),"release-nested-")),live=join(base,"live"),state=join(base,"state"),environment={SEMIO_LAND_CACHE:join(base,"land"),SEMIO_LANGUAGE:"en"};
 try{mkdirSync(join(live,"project"),{recursive:true});mkdirSync(state);writeFileSync(join(live,"project","input.rs"),"outer");writeFileSync(join(live,"Cargo.lock"),"locked");
  const outer=await captureCheckoutSnapshotV1({workspace:live,state,environment,entries:["project","Cargo.lock"],readOnly:false,retention:{minimumFreeBytes:0}}),inner=await captureCheckoutSnapshotV1({workspace:outer.root,state,environment,entries:["project","Cargo.lock"],readOnly:false,retention:{minimumFreeBytes:0}});
  expect((await requireCheckoutSnapshotRootV1(inner.root,outer.root,environment)).digest).toBe(inner.digest);
  const jobs=[job("flow-wasm",[],join(outer.root,"project"))],options={jobs,store:memoryStore(),generationId:"g",toolchain:"t",lockfileSha256:"a".repeat(64),outputRoot:base};
  await expect(withReleaseJobPhasesV1({...options,sourceDigest:releaseSourceDigestV1 as never},async()=>true)).rejects.toThrow();
  const sourceDigest=releaseJobSourceDigestV1(outer.root),roots=[join(outer.root,"project")];expect(sourceDigest(roots)).toBe(python({base:outer.root,roots},"--digest"));
  expect(await withReleaseJobPhasesV1({...options,sourceDigest},async phases=>Boolean(phases))).toBe(true);
  writeFileSync(join(live,"project","input.rs"),"later");expect(sourceDigest(roots)).toBe(python({base:outer.root,roots},"--digest"));expect((await requireCheckoutSnapshotRootV1(inner.root,outer.root,environment)).digest).toBe(inner.digest);
 }finally{rmSync(base,{recursive:true,force:true});}
},30000);

test("a pipeline without declared outputs gets no hook", async () => {
  expect(await withReleaseJobPhasesV1({ jobs: [job("a")], store: memoryStore(), generationId: "g", toolchain: "t", lockfileSha256: "l", sourceDigest: () => "d", outputs: {} }, async phases => phases)).toBeUndefined();
});

test("the source digest is content based and machine independent: build output, mtimes and the checkout path never key it; Python computes the same digest", () => {
  const one = mkdtempSync(join(tmpdir(), "release-digest-")), two = mkdtempSync(join(tmpdir(), "release-digest-"));
  try {
    mkdirSync(join(one, "crates/a/src"), { recursive: true }); writeFileSync(join(one, "crates/a/src/a.rs"), "x"); writeFileSync(join(one, "crates/a/Cargo.toml"), "[package]\n");
    const roots = (base: string) => [join(base, "crates/a"), join(base, "crates/absent")], before = releaseSourceDigestV1(roots(one), one);
    expect(before).toBe(python({ base: one, roots: roots(one) }, "--digest"));
    mkdirSync(join(one, "crates/a/dist/wasm/release"), { recursive: true }); writeFileSync(join(one, "crates/a/dist/wasm/release/out.wasm"), "y");
    expect(releaseSourceDigestV1(roots(one), one)).toBe(before);
    utimesSync(join(one, "crates/a/src/a.rs"), new Date(1_000_000), new Date(1_000_000));
    expect(releaseSourceDigestV1(roots(one), one), "an mtime is no input").toBe(before);
    cpSync(one, two, { recursive: true });
    expect(releaseSourceDigestV1(roots(two), two), "another checkout path with equal content digests equally").toBe(before);
    writeFileSync(join(one, "crates/a/src/a.rs"), "y");
    expect(releaseSourceDigestV1(roots(one), one), "the same size with other content is another digest").not.toBe(before);
    expect(releaseSourceDigestV1(roots(one), one)).toBe(python({ base: one, roots: roots(one) }, "--digest"));
  } finally { rmSync(one, { recursive: true, force: true }); rmSync(two, { recursive: true, force: true }); }
});

test("the second machine restores the output members of a node by its phase key and rebuilds nothing; a restore that fails, a refused offer and a missing share never fail a build", async () => {
  const fleet = new Map<string, string>(), asked: string[] = [];
  const share = (refuse = false): ReleaseJobShareV1 => ({
    offer: async (id, key, members, base) => { if (refuse) throw new Error("fleet refused"); fleet.set(`${id}:${key}`, members.map(member => join(base, member)).join("\n")); for (const member of members) cpSync(join(base, member), join(fleetRoot, key, member), { recursive: true }); return true; },
    restore: async (id, key, members, base) => { asked.push(`${id}:${key}`); if (!fleet.has(`${id}:${key}`)) return false; for (const member of members) cpSync(join(fleetRoot, key, member), join(base, member), { recursive: true }); return true; },
  });
  const fleetRoot = mkdtempSync(join(tmpdir(), "release-fleet-"));
  const machine = () => { const root = mkdtempSync(join(tmpdir(), "release-machine-")); mkdirSync(join(root, "out"), { recursive: true }); return { root, out: join(root, "out"), store: memoryStore() }; };
  const run = async (m: ReturnType<typeof machine>, shared: ReleaseJobShareV1 | undefined, write: boolean, digest = "digest") => {
    const ran: string[] = [];
    const jobs = pipeline.map(row => ({ ...row, cwd: join(m.root, row.id) }));
    const receipt = await withReleaseJobPhasesV1({ jobs, store: m.store, generationId: "release:t", toolchain: "t", lockfileSha256: "a".repeat(64), sourceDigest: () => digest, outputRoot: m.out, ...shared === undefined ? {} : { share: shared } }, async phases => {
      const row = jobs.find(candidate => candidate.id === "flow-wasm")!, decision = await phases!.begin(row);
      if (decision.reused) return decision.receiptId;
      ran.push(row.id);
      if (write) { mkdirSync(join(m.out, "browser/release/flow"), { recursive: true }); writeFileSync(join(m.out, "browser/release/flow/a.wasm"), "wasm"); }
      return decision.settle();
    });
    return { ran, receipt };
  };
  try {
    const one = machine(), first = await run(one, share(), true);
    expect(first.ran).toEqual(["flow-wasm"]);
    const two = machine(), second = await run(two, share(), false);
    expect(second.ran, "the second machine builds nothing").toEqual([]);
    expect(readFileSync(join(two.out, "browser/release/flow/a.wasm"), "utf8")).toBe("wasm");
    expect(second.receipt, "both machines seal the same receipt id, so dependents key equally").toBe(first.receipt);
    expect(asked.length, "the first machine asked and missed, the second asked the same key and hit").toBe(2);
    expect(asked[1]).toBe(asked[0]!);
    const three = machine(), unknown = await run(three, share(), true, "other");
    expect(unknown.ran, "an unknown key is built").toEqual(["flow-wasm"]);
    const four = machine(), refused = await run(four, share(true), true, "fourth");
    expect(refused.ran, "a refusing fleet never fails the build").toEqual(["flow-wasm"]);
    const five = machine(), alone = await run(five, undefined, true, "fifth");
    expect(alone.ran).toEqual(["flow-wasm"]);
  } finally { rmSync(fleetRoot, { recursive: true, force: true }); }
});
