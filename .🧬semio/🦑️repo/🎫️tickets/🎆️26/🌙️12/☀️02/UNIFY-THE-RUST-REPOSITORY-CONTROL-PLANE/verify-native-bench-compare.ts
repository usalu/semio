import { strict as assert } from "node:assert";
import { arch, cpus, platform, totalmem } from "node:os";
import { mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = process.cwd(), ticket = import.meta.dir, binary = resolve(process.argv[2]!);
const work = join(ticket, "🗑️generated", "bc");
const source = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/🏎️bench");
const fixture = await Bun.file(join(source, "🧪️tests/🧫️fixtures/🔣️.json")).json();
const cases = await Bun.file(join(source, "🧪️tests/🧫️fixtures/compare-cli.json")).json();
const { benchHistoryFolderV1, runBenchCommandV1 } = await import(pathToFileURL(join(source, "⌨️command/🟦️.ts")).href);
const { benchHostV1 } = await import(pathToFileURL(join(source, "🟦️.ts")).href);
const { default: Ajv } = await import(Bun.resolveSync("ajv", source));
const schema = await Bun.file(join(source, "🧬️schema/🔣️.json")).json();
const validate = new Ajv({ strict: false }).compile({ ...schema, required: undefined, additionalProperties: undefined, $ref: "#/definitions/Comparison" });
await mkdir(work, { recursive: true });
process.env.SEMIO_MACHINE_STATE_DIRECTORY = "";
const env = { ...process.env, PATH: join(work, "no-tools"), SEMIO_WORKSPACE_ROOT: work, SEMIO_SCRIPT_PROGRESS: "machine", SEMIO_LANGUAGE: "en" };
const put = async (directory: string, name: string, content: string) => {
  const file = join(directory, name);
  await mkdir(dirname(file), { recursive: true });
  await writeFile(file, content);
};
const vectors = (name: string) => fixture.comparisons.find((row: { name: string }) => row.name === name);
const reports = async (name: string) => {
  const row = vectors(name);
  await put(work, "current.json", JSON.stringify(row.current));
  await put(work, "baseline.json", JSON.stringify(row.baseline));
  return row;
};
const go = async (args: string[], extra: Record<string, string> = {}) => {
  const start = performance.now();
  const child = Bun.spawn([binary, ...args], { cwd: work, env: { ...env, ...extra }, stdout: "pipe", stderr: "pipe" });
  const [out, err, code] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
  return { out, err, code, milliseconds: performance.now() - start };
};
const oracle = async (args: string[]) => {
  let out = "", err = "", code = 0;
  const sample = () => benchHostV1({ platform: platform(), arch: arch(), cpus: Math.max(1, cpus().length), memoryBytes: totalmem(), load1: null });
  const ports = {
    platform: platform(), tmpdir: () => work, home: () => work, environment: env,
    progress: async () => {},
    overrides: { sample },
    readText: (path: string) => readFile(resolve(work, path), "utf8"),
    list: (folder: string) => readdir(resolve(work, folder)).catch(error => { if (error.code === "ENOENT") return []; throw error; }),
    writeText: async (path: string, data: string) => put(work, path, data),
    write: (text: string) => { out = text + "\n"; },
  };
  const start = performance.now();
  try { await runBenchCommandV1(work, args, ports); } catch (failure) { code = 1; err = (failure as Error).message; }
  return { out, err, code, milliseconds: performance.now() - start };
};
const observables: unknown[] = [];
for (const row of cases.passes) {
  await reports(row.sample);
  const flags = ["--current=current.json", "--baseline", "baseline.json", "--lang", row.locale, ...(row.format === "json" ? ["--json"] : [])];
  const compare = ["bench", "compare", ...flags];
  const expected = await oracle([...compare, "--markdown=oracle/out.md"]);
  const actual = await go([...compare, "--markdown=native/out.md"]);
  assert.equal(actual.code, row.code, actual.err);
  assert.equal(actual.code, expected.code);
  assert.match(actual.err, /"command":"bench:compare"/u);
  if (row.error) {
    assert.ok(actual.err.includes(row.error));
    assert.ok(actual.err.includes(expected.err));
  }
  assert.equal(actual.out, expected.out, row.sample);
  if (row.format === "json") assert.ok(validate(JSON.parse(actual.out)), JSON.stringify(validate.errors));
  assert.equal(await readFile(join(work, "native/out.md"), "utf8"), await readFile(join(work, "oracle/out.md"), "utf8"), row.sample);
  observables.push({ sample: row.sample, locale: row.locale, code: actual.code, nativeMilliseconds: actual.milliseconds, tsBodyMilliseconds: expected.milliseconds });
}
const history = cases.history, sample = vectors(history.sample);
const host = [platform(), arch(), Math.max(1, cpus().length)].join("-"), folder = benchHistoryFolderV1(work);
assert.ok(folder.startsWith(work + "/") || folder.startsWith(work + "\\"));
for (const directory of [folder, join(work, "h")]) {
  await put(directory, [history.newer, host].join("-") + ".json", JSON.stringify(sample.current));
  await put(directory, [history.older, host].join("-") + ".json", JSON.stringify(sample.baseline));
  for (const name of history.ignored) await put(directory, name, "ignored");
}
for (const options of [[], ["--history=h"]]) {
  const argv = ["bench", "compare", "--json", ...options];
  const expected = await oracle(argv), actual = await go(["--tool=semio", ...argv]);
  assert.equal(actual.code, 0, actual.err);
  assert.equal(actual.out, expected.out);
}
for (const options of [["--lang=en"], ["--lang=de"], ["--json"]]) {
  const expected = await oracle(["bench", "list", ...options]);
  const actual = await go(["bench", "list", ...options]);
  assert.equal(actual.code, 0, actual.err);
  assert.equal(actual.out, expected.out);
}
await put(work, "invalid.json", JSON.stringify({ ...sample.current, extra: true }));
await put(work, "syntax.json", "{");
for (const row of cases.refusals) {
  const argv = ["bench", "compare", ...row.arguments];
  const expected = await oracle(argv), actual = await go(argv);
  assert.equal(actual.code, 1, actual.err);
  assert.equal(actual.out, "");
  assert.ok(expected.err.includes(row.error) && actual.err.includes(row.error), JSON.stringify({ row, expected, actual }));
}
console.log(JSON.stringify({ cases: observables, history: [folder, join(work, "h")], refusals: cases.refusals.length }, null, 2));
const expired = await go(["bench", "compare", "--json"], { SEMIO_SCRIPT_PROCESS_INVOCATION: JSON.stringify({ deadlineEpochMilliseconds: 1 }) });
assert.equal(expired.code, 143, expired.err);
assert.equal(expired.out, "");
assert.match(expired.err, /Bench comparison cancelled/u);
if (platform() !== "win32") {
  const repeated = Array(45_000).fill(sample.current.rows[0]);
  await put(work, "large.json", JSON.stringify({ ...sample.current, rows: repeated }));
  const argv = [binary, "bench", "compare", "--json", "--current=large.json", "--baseline=baseline.json", "--markdown=cancelled.md"];
  const task = Bun.spawn(argv, { cwd: work, env, stdout: "pipe", stderr: "pipe" });
  const stdout = new Response(task.stdout).text();
  const reader = task.stderr.getReader();
  const decode = new TextDecoder();
  let stderr = "";
  const started = performance.now();
  for (;;) {
    const piece = await reader.read();
    assert.ok(!piece.done, stderr);
    stderr += decode.decode(piece.value, { stream: true });
    if (stderr.includes('"command":"bench:compare"')) { task.kill("SIGINT"); break; }
  }
  for (;;) {
    const piece = await reader.read();
    if (piece.done) break;
    stderr += decode.decode(piece.value, { stream: true });
  }
  assert.equal(await task.exited, 130, stderr);
  assert.equal(await stdout, "");
  assert.match(stderr, /Bench comparison cancelled/u);
  assert.equal(await Bun.file(join(work, "cancelled.md")).exists(), false);
  console.log(JSON.stringify({ cancellation: 130, deadline: 143, milliseconds: performance.now() - started }));
}
