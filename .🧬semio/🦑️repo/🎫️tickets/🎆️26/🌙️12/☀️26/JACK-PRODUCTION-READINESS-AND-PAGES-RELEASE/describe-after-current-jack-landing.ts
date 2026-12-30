import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {join, relative} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {releaseComponentPins} from "./verify-component-snapshot";

const workspace = process.cwd();
const ticket = import.meta.dirname;
const [landing, option, ...extra] = process.argv.slice(2);
assert.match(landing ?? "", /^\d{8}T\d{9}Z-\d+-[a-z0-9]{6}$/u);
assert(option === undefined || option === "--check");
assert.equal(extra.length, 0);
const runRecord = join(workspace, ".cache", "f", "runs", landing!, "run.json");
const watcherPath = join(ticket, "land-current-jack-release.ts");
const watcherCommands = new Set([watcherPath, relative(workspace, watcherPath)].map(path => "repo tools exec --light bun -- " + path));
const stop = new AbortController();
const interrupt = () => stop.abort();
process.once("SIGINT", interrupt);
process.once("SIGTERM", interrupt);

async function landingState() {
  const record = JSON.parse(await readFile(runRecord, "utf8"));
  assert.equal(record.id, landing);
  assert(watcherCommands.has(record.command), "Unexpected landing command");
  if (record.state === "running") {
    process.kill(record.pid, 0);
    return "running";
  }
  assert.equal(record.state, "finished", landing);
  assert.equal(record.exitCode, 0, landing);
  return "finished";
}

try {
  const initial = await landingState();
  if (option === "--check") {
    console.log("The expected landing continuation is " + initial + ".");
  } else {
    const lock = preparePersistentPhysicalLockV1(join(ticket, "🗑️generated", "jack-browser-descriptor-dispatch.l"));
    try {
      assert(lock.tryLock("exclusive"), "The Jack descriptor already has an owner");
      lock.verify();
      console.log("Waiting for verified release source landing " + landing + ".");
      while (await landingState() === "running") await delay(20_000, undefined, {signal: stop.signal});
      for (const {path, sha256} of releaseComponentPins) {
        const bytes = await readFile(join(workspace, path));
        assert.equal(createHash("sha256").update(bytes).digest("hex"), sha256, path);
      }
      const child = Bun.spawn(["repo", "dev", "browser-describe", "trinity"], {
        cwd: workspace, stdin: "ignore", stdout: "inherit", stderr: "inherit", signal: stop.signal,
      });
      assert.equal(await child.exited, 0, "Jack browser descriptor did not pass");
    } finally {
      lock.close();
    }
  }
} finally {
  process.removeListener("SIGINT", interrupt);
  process.removeListener("SIGTERM", interrupt);
}
