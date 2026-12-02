#!/usr/bin/env repo
import assert from "node:assert/strict";
import { access } from "node:fs/promises";
import { basename, join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { serveInstanceLayoutV1, readServeInstanceLeaseV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/🟦️.ts";
import { root, startSweepCommand } from "./guarded-play.ts";

const [snapshot, port] = process.argv.slice(2);
assert(snapshot && port, "Expected managed checkout and local port");
const run = startSweepCommand(["repo", join(import.meta.dirname, "serve-play-native.ts")], new AbortController().signal, {
  cwd: root,
  env: { ...process.env, NORM_PLAY_SUPERVISED: "1", NORM_PLAY_REPLAY_SOURCE: snapshot, SEMIO_TECH_PLAY_SCOPE: "standards", SEMIO_TECH_PLAY_PORT: port },
  stdio: ["pipe", "inherit", "inherit"],
}, true);
const { child } = run;
const layout = serveInstanceLayoutV1(root, `norm-replay-${child.pid}-${basename(snapshot)}`, "standards", "prototype");
const origin = `http://127.0.0.1:${port}/`;
try {
  const started = Date.now();
  for (;;) {
    assert(child.exitCode === null, "Replay server exited before readiness");
    const response = await fetch(origin, { signal: AbortSignal.timeout(2_000) }).catch(() => undefined);
    await response?.body?.cancel();
    if (response?.ok && readServeInstanceLeaseV1(layout)?.pid === child.pid) break;
    assert(Date.now() - started < 60_000, "Replay server did not become ready");
    await sleep(250);
  }
  await Promise.all([layout.modules, layout.activation, layout.lease].map(path => access(path)));
  run.stop();
  assert.equal(await run.exit, 0, "Replay server failed to shut down under supervision");
  for (const path of [layout.modules, layout.activation, layout.extensions, layout.lease]) {
    await assert.rejects(access(path), { code: "ENOENT" });
  }
  console.log("The replay served HTTP and released its private modules and lease on supervised shutdown.");
} finally {
  run.stop();
  await run.exit;
}
