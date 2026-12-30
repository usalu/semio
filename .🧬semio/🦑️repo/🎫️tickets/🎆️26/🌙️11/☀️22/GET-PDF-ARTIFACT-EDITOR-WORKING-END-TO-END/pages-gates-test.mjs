import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { delimiter, join } from "node:path";
import { fileURLToPath } from "node:url";

/** ✅️ Checks stage validation and exit propagation of the POSIX release gate. */
const here = fileURLToPath(new URL(".", import.meta.url));
const runner = join(here, "run-new.sh");
const fixture = JSON.parse(readFileSync(join(here, "pages-gates-cases.json"), "utf8"));
const run = (args, env = process.env) => spawnSync("/bin/sh", args, { env, encoding: "utf8" });
for (const stage of fixture.invalid) {
  const result = run([runner, "runner-probe", stage]);
  assert.equal(result.status, 2, result.stderr);
}
const listing = run([runner, "list"]);
assert.equal(listing.status, 0, listing.stderr);
assert.match(listing.stdout, /sweep-boot en \+ sweep-persistence/);

const tmp = mkdtempSync(join(here, "🗑️generated", "runner-"));
try {
  const commands = Object.entries(fixture.exits).map(([name, status]) => `  ${name}) printf '%s\\n' "$2"; exit ${status} ;;`).join("\n");
  writeFileSync(join(tmp, "sh"), `#!/bin/sh\ncase "$2" in\n${commands}\n  *) exit 92 ;;\nesac\n`, { mode: 0o700 });
  const result = run([runner, "runner-probe", ...fixture.selected], { ...process.env, PATH: tmp + delimiter + process.env.PATH });
  assert.equal(result.status, fixture.expectedExit, result.stderr);
  assert.deepEqual(result.stdout.trim().split("\n").filter(line => line.startsWith("runner-probe")), Object.keys(fixture.exits));
} finally {
  rmSync(tmp, { recursive: true, force: true });
}
