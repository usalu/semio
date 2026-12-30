import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { tmpdir } from "node:os";

const repo = process.cwd();
const landRoot = join(repo, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land");
const land = await import(join(landRoot, "🟦️.ts"));
const { landBatchV1 } = await import(join(landRoot, "🧺️batch/🟦️.ts"));
const { stageLockBatchV1 } = await import(join(landRoot, "🎭️stage-run/🔒️lock/🟦️.ts"));
const { STAGE_RUN_PROTOCOL_V1 } = await import(join(landRoot, "🎭️stage-run/🟦️.ts"));
const { pinnedRustToolchainV1 } = await import(join(repo, "🧰️framework/🔨️modules/🏃️process/🧪️testing/🧰️toolchain/📌️pinned/🟦️.ts"));
const environment = { ...Object.fromEntries(Object.entries(process.env).filter(([name]) => !/^(RUSTC|RUSTFLAGS|CARGO_BUILD_|CARGO_ENCODED_|CARGO_TARGET_DIR)/u.test(name))), ...pinnedRustToolchainV1().environment, CARGO_BUILD_RUSTC: "rustc", CARGO_BUILD_RUSTC_WRAPPER: "", CARGO_NET_OFFLINE: "true" };
const oracle = JSON.parse(readFileSync(join(import.meta.dir, "closed-slices.json"), "utf8"));
const { landEmptySuiteTablesV1 } = await import(join(landRoot, "🧪️tests/🗂️suite-tables/🟦️.ts"));
const fixture = JSON.parse(readFileSync(join(landRoot, "🎭️stage-run/🔒️lock/🧪️tests/🔣️.json"), "utf8"));
const put = (root: string, path: string, data: string) => { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), data); };
const packages = (bytes: string) => (Bun.TOML.parse(bytes) as any).package.map((row: any) => [row.name, row.version, ...(row.dependencies ?? []).map((value: string) => value.split(" ")[0]).sort()]).sort((a: any, b: any) => JSON.stringify(a).localeCompare(JSON.stringify(b)));

test("actual cumulative Cargo locks require every receipted slice in atomic land", async () => {
 const directory = mkdtempSync(join(tmpdir(), "semio-lock-"));
 try {
  const root = join(directory, "live"), first = join(directory, "s1"), second = join(directory, "s2"), output = join(directory, "locks");
  for (const [path, content] of Object.entries(fixture.live)) put(root, path, content as string);
  mkdirSync(join(root, "locks"), { recursive: true });
  const original = land.readLandPolicyV1();
  const policy = { ...original, areas: [{ prefix: "✏️s", area: "derive", cadence: "closure" }], limits: { ...original.limits, maximumEntries: 1 }, locks: { ...original.locks, root: "locks", waitMilliseconds: 50, pollMilliseconds: 1 }, cadence: { ...original.cadence, batch: { ...original.cadence.batch, maximumChangesets: 8 } } };
  const changes: [string, string][] = [["✏️s/ws/util/Cargo.toml", fixture.live["✏️s/ws/util/Cargo.toml"].replace("0.1.0", "0.1.1")], ["✏️s/other/Cargo.toml", fixture.live["✏️s/other/Cargo.toml"] + "\n# source fixture\n"]];
  for (const [directory, rows] of [[first, changes.slice(0, 1)], [second, changes.slice(1)]] as const) {
   land.landCheckoutV1(root, directory, rows.map(row => row[0]), { lane: "T1", title: "fixture" }, root, policy);
   for (const [path, content] of rows) put(directory, "tree/" + path, content);
  }
  const closure = land.landClosureIdentityV1([first, second].map(path => land.landChangesetV1(path, policy)));
  for (const path of [first, second]) { const file = join(path, "stage.json"), row = JSON.parse(readFileSync(file, "utf8")); row.closure = closure; writeFileSync(file, JSON.stringify(row)); }
  const calls: string[][] = [];
  const result = await stageLockBatchV1({ root, directory: output, inputs: [first, second], files: [], language: "en", environment: process.env }, {
   policy: { ...policy, limits: { ...policy.limits, maximumEntries: 1 } }, journal: null, overlayBase: join(directory, "overlay"), rule: { ...STAGE_RUN_PROTOCOL_V1, maximumOverlayCharacters: 512 },
   build: async (_root: string, overlay: string) => { mkdirSync(join(overlay, "✏️s"), { recursive: true }); writeFileSync(join(overlay, ".land-overlay"), "1\n"); },
   cargo: async (run: any) => { calls.push([...run.arguments]); const result = spawnSync(process.env.SEMIO_TOOL_CARGO ?? "cargo", [...run.arguments], { cwd: run.overlay, encoding: "utf8", env: environment }); return { status: result.status, output: result.stdout + result.stderr }; }
  });
  expect(result.status, result.lines.join("\n")).toBe("passed");
  expect(result.stages).toHaveLength(2); expect(calls).toHaveLength(2);
  const slices = result.stages!.map((path: string) => land.landChangesetV1(path, policy));
  expect(slices.map((row: any) => row.entries.map((entry: any) => entry.path)).flat().sort()).toEqual(["✏️s/other/Cargo.lock", "✏️s/ws/Cargo.lock"]);
  expect(slices.every((row: any) => row.stage.lockGroup?.count === 2)).toBe(true);
  expect(land.landLockGroupIdentityV1(slices)).toBe(slices[0].stage.lockGroup.sha256);
  for (const slice of slices) for (const entry of slice.entries) {
   const fromStage = slice.bytes.get(entry.path); const actual = readFileSync(join(result.overlay, entry.path));
   expect(packages(Buffer.from(fromStage).toString())).toEqual(packages(actual.toString()));
   expect(packages(actual.toString())).toEqual(oracle.locks[entry.path]);
  }
  const options = { ...land.landArgumentsV1(["x"]), lane: "T1", wave: "Wave T" };
  const template = { options, language: "en", environment: {} };
  const before = Object.fromEntries([...changes.map(([path]) => path), ...Object.keys(oracle.locks)].map(path => [path, readFileSync(join(root, path), "utf8")]));
  for (const included of result.stages!) {
   const denied = await landBatchV1(root, { directories: [first, second, included], template }, {}, policy);
   expect(denied.status).toBe("refused"); expect(denied.landed).toHaveLength(0);
   for (const [path, bytes] of Object.entries(before)) expect(readFileSync(join(root, path), "utf8")).toBe(bytes);
  }
  const livePolicy = { ...policy, areas: [{ prefix: "✏️s", area: "derive", cadence: "closure" }], landings: { ...policy.landings, file: "../landings.md" }, overlay: { ...policy.overlay, retain: false, roots: ["✏️s"], rustRoots: [], rootFiles: [], links: landEmptySuiteTablesV1(root) } };
  const pass = async () => ({ passed: true, lines: [] });
  const complete = await landBatchV1(root, { directories: [first, second, ...result.stages!], template }, { running: async () => [], bench: pass, typecheck: pass, tests: pass, rust: pass, affected: async () => [], cacheDirectory: join(directory, "cache"), now: () => new Date(2026, 10, 27, 12, 3, 0).getTime() }, livePolicy);
  expect(complete.status, complete.reason).toBe("landed");
  expect(complete.landed).toHaveLength(4);
  for (const [path, content] of changes) expect(readFileSync(join(root, path), "utf8")).toBe(content);
  for (const [path, expected] of Object.entries(oracle.locks)) expect(packages(readFileSync(join(root, path), "utf8"))).toEqual(expected);
 } finally { rmSync(directory, { recursive: true, force: true }); }
}, 30000);
