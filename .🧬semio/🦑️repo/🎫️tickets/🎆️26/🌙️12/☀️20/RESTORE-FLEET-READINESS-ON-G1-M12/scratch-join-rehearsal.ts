import { randomUUID } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, readFileSync, readdirSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { basename, dirname, join, relative, resolve, sep } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const fail = (message: string): never => { throw Error(message); };
const ticket = realpathSync(dirname(fileURLToPath(import.meta.url)));
const generated = realpathSync(join(ticket, "🗑️generated"));
const repo = join(homedir(), ".local", "bin", "repo");
const arg = process.argv.slice(2);
if (arg.length !== 1 || !["--check", "--run"].includes(arg[0])) fail("Use --check or --run");
if (dirname(generated) !== ticket || basename(generated) !== "🗑️generated" || !existsSync(repo)) fail("Expected ticket-local generated directory and account repo");
if (arg[0] === "--check") { console.log(JSON.stringify({ result: "syntax-ok", generated, note: "No scratch work or replica command was started" })); process.exit(0); }
const scratch = join(generated, `scratch-join-${randomUUID()}`);
mkdirSync(scratch, { mode: 0o700 });
const store = join(scratch, "store"), a = join(scratch, "a"), b = join(scratch, "b");
for (const path of [store, a, b]) mkdirSync(path, { mode: 0o700 });
for (const path of [scratch, store, a, b]) {
  const resolved = realpathSync(path), rel = relative(generated, resolved);
  if (!rel || rel.startsWith(`..${sep}`) || rel === ".." || resolve(path) !== resolved || lstatSync(path).isSymbolicLink()) fail("Scratch path escaped the generated directory");
}
const environment = { ...process.env, TMPDIR: scratch };
for (const name of ["SEMIO_FLEET_ENTRY", "SEMIO_FLEET_ENTRY_DIR", "SEMIO_FLEET_BOOT_ROOT", "SEMIO_FLEET_RESTART", "SEMIO_FLEET_SIDECARS"]) delete environment[name];
const steps: {name: string; exit: number | null}[] = [];
const invoke = (verb: string, origin: string, tree: string) => {
  const command = ["replica", verb, "--group", "g1", "--origin", origin, "--store", store, "--worktree", tree, "--language", "en"];
  const result = spawnSync(repo, command, { cwd: ticket, env: environment, encoding: "utf8", timeout: 30000 });
  steps.push({ name: verb, exit: result.status });
  if (result.status !== 0) fail(`${verb} failed or timed out: ${(result.stderr || result.stdout || String(result.error)).slice(0, 1000)}`);
};
let passed = false;
try {
  writeFileSync(join(a, "file.txt"), "peer head\n");
  writeFileSync(join(b, "file.txt"), "stale local\n");
  invoke("seed", "g1-rehearsal-a", a);
  invoke("join", "g1-rehearsal-b", b);
  if (readFileSync(join(b, "file.txt"), "utf8") !== "peer head\n") fail("Join did not install the peer head");
  const lost = join(b, ".cache", "f", "lost");
  const files = (directory: string): string[] => existsSync(directory) ? readdirSync(directory, { withFileTypes: true }).flatMap(entry => entry.isDirectory() ? files(join(directory, entry.name)) : entry.isFile() ? [join(directory, entry.name)] : []) : [];
  if (!files(lost).some(path => { try { return readFileSync(path, "utf8") === "stale local\n"; } catch { return false; } })) fail("Join did not retain the stale local bytes");
  const segments = files(join(store, "v1", "origins", "g1-rehearsal-b", "segments"));
  const events = segments.flatMap(path => readFileSync(path, "utf8").split("\n").filter(Boolean));
  if (events.length !== 0) fail("The joining origin wrote journal events");
  passed = true;
  console.log(JSON.stringify({ result: "passed", steps, staleBytesRetained: true, peerHeadApplied: true, joiningOriginEvents: 0, limitation: "This one-shot join does not establish a durable publication hold or later daemon behavior" }));
} catch (error) {
  writeFileSync(join(scratch, "failure.md"), `# Scratch join failure\n\n${String(error)}\n\nSteps: ${JSON.stringify(steps)}\n`);
  console.error(`Scratch diagnostics retained at ${scratch}`);
  throw error;
} finally {
  if (passed) rmSync(scratch, { recursive: true, force: true });
}
