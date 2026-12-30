/** 🧪️ Runs the Wasm-backed lifecycle law after the observed component build succeeds. */
import { readdir, stat } from "node:fs/promises";
import { join, resolve } from "node:path";

const [runPath, capturePath, lanePath] = process.argv.slice(2).map(path => resolve(path));
if (!runPath || !capturePath || !lanePath) throw Error("Expected the managed run record, Cargo capture, and warm lane");

const groupPath = resolve("🌎️hub/🧩️compositions/📕️norm/🧪️tests/♻️group-lifecycle/🔣️.json");
const guestLaws = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️tests/🏛️guest-laws/📦️packages/🦀️rust/Cargo.toml";
const { members } = await Bun.file(groupPath).json() as { members: { component: string }[] };
const describeRun = () => Bun.file(runPath).json() as Promise<{ pid: number; state: string; exitCode: number | null; startedAtMs: number }>;
const deadline = Date.now() + 3 * 60 * 60_000;
let run = await describeRun();
console.log(`Waiting for component build ${runPath}`);
while (run.state === "running" && Date.now() < deadline) {
  process.kill(run.pid, 0);
  await Bun.sleep(10_000);
  run = await describeRun();
}
if (run.state !== "finished" || run.exitCode !== 0) throw Error(`Component build ${run.state} with exit ${run.exitCode}`);

const capture = await Bun.file(capturePath).json() as { schema: string; exit: { status: number } };
if (capture.schema !== "semio.cargo.capture/v1" || capture.exit.status !== 0) throw Error("Expected a successful managed Cargo capture");

const nested = (await readdir(lanePath, { withFileTypes: true })).filter(entry => entry.isDirectory() && entry.name.startsWith("t-")).map(entry => join(lanePath, entry.name));
const candidates = [lanePath, ...nested].map(path => join(path, "wasm32-wasip2", "debug"));
const observed = await Promise.all(candidates.map(async path => {
  const files = await Promise.all(members.map(({ component }) => stat(join(path, component)).catch(() => undefined)));
  return files.every(file => file?.isFile() && file.mtimeMs >= run.startedAtMs) ? path : undefined;
}));
const groups = observed.filter(path => path !== undefined);
if (groups.length !== 1) throw Error(`Expected one fresh six-component output directory, found ${groups.length}`);

console.log(`Running the Wasm lifecycle law from ${groups[0]}`);
const child = Bun.spawn(["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--", "test", "--manifest-path", guestLaws, "--lib", "--", "--ignored", "a_component_group_loads"], {
  env: { ...process.env, SEMIO_COMPONENT_GROUP: groupPath, SEMIO_COMPONENT_GROUP_DIST: groups[0] },
  stdout: "inherit",
  stderr: "inherit",
});
process.exitCode = await child.exited;
