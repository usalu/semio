const { spawn, spawnSync } = require("node:child_process");
const { existsSync, readFileSync } = require("node:fs");
const { join } = require("node:path");
const { setTimeout: delay } = require("node:timers/promises");

const [workspace, log] = process.argv.slice(2);
if (!workspace || !log || !existsSync(join(workspace, "Cargo.toml")) || !existsSync(log)) throw Error("Provide the native-check workspace and current local admission log");
const remoteGrant = 1281;
const minimumVisibleHeadroom = 1536;
const stop = new AbortController();
const deadline = performance.now() + 5 * 60 * 1000;
let child;
for (const signal of ["SIGINT", "SIGTERM"]) process.once(signal, () => {
  stop.abort();
  child?.kill(signal);
});

function localCanStillUsePeer() {
  const output = readFileSync(log, "utf8");
  return !/^ *(?:Checking |Compiling |error[\[:])|^Run .+ ended with exit code /mu.test(output);
}

function availablePeer() {
  const fetched = spawnSync("repo", ["tools", "exec", "--light", "bun", "--", join(__dirname, "fleet-signed-load-snapshot.ts")], {
    encoding: "utf8", timeout: 10000,
  });
  if (fetched.status !== 0) return undefined;
  const line = fetched.stdout.split("\n").find(text => text.startsWith('{"expireSeconds":'));
  if (!line) return undefined;
  const { machines, expireSeconds } = JSON.parse(line);
  return machines.filter(row => /^g1-m\d+$/u.test(row.origin) && row.ageSeconds < expireSeconds &&
      row.headroom && row.worker === "idle" && row.claimable === true &&
      row.cooldowns.length === 0 && row.freeMegabytes >= minimumVisibleHeadroom)
    .sort((left, right) => right.freeMegabytes - left.freeMegabytes)[0];
}

async function main() {
  while (!stop.signal.aborted && performance.now() < deadline && localCanStillUsePeer()) {
    const peer = availablePeer();
    if (peer && !stop.signal.aborted && localCanStillUsePeer()) {
      console.log("Submitting one scoped check through enrolled fleet admission", peer.origin, peer.freeMegabytes);
      child = spawn("repo", ["fleet", "run", "--on=" + peer.origin, "--memory=" + remoteGrant, "--seconds=300",
        "cargo", "check", "--", workspace], { stdio: "inherit" });
      process.exitCode = await new Promise((resolve, reject) => {
        child.once("error", reject);
        child.once("exit", (code, signal) => resolve(code ?? (signal === "SIGINT" ? 130 : 143)));
      });
      return;
    }
    await delay(30000, undefined, { signal: stop.signal });
  }
  console.log(localCanStillUsePeer() ? "No enrolled worker reached the scoped check margin" : "The local check advanced or ended");
}
main().catch(error => {
  if (stop.signal.aborted) process.exitCode = 130;
  else { console.error(error.message); process.exitCode = 1; }
});
