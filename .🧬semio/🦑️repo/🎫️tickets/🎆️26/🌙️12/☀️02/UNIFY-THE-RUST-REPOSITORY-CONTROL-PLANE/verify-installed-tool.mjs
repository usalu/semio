import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { randomUUID } from "node:crypto";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

export function verifyToolDispatch(executable, root) {
  const challenge = randomUUID();
  const program = "import json,sys; print(json.dumps([sys.argv[1], sys.implementation.name]))";
  const run = spawnSync(executable, ["tools", "exec", "--light", "python", "--", "-c", program, challenge], {
    cwd: root, encoding: "utf8", timeout: 30000
  });
  if (run.error) throw run.error;
  assert.equal(run.status, 0, run.stderr);
  assert.deepEqual(JSON.parse(run.stdout), [challenge, "cpython"]);
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  verifyToolDispatch(process.argv[2], process.argv[3]);
  console.log("Public tool dispatch passed");
}
