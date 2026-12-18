import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";

const root = join(".cache", "f", "runs");
const pattern = /repo-mcp:install|cad-cad-rs|test-authenticated-cad|cad react|dependencies (?:sync|ensure)|tools setup/u;
const entries = (await readdir(root)).filter(name => /^\d{8}T\d{9}Z-/u.test(name)).sort().slice(-60).reverse();
for (const name of entries) {
  const raw = await readFile(join(root, name, "run.json"), "utf8").catch(() => undefined);
  if (!raw) continue;
  const run = JSON.parse(raw);
  if (!pattern.test(run.command)) continue;
  const { id, pid, command, state, exitCode, startedAtMs, finishedAtMs } = run;
  console.log(JSON.stringify({ id, pid, command, state, exitCode, startedAtMs, finishedAtMs }));
}
