import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { processPidLivenessV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🫀️pid-existence/🟦️.ts";

const owner = Number(process.argv[2]);
assert.ok(Number.isSafeInteger(owner) && owner > 0, "Provide the canonical Note launch PID");
const url = new URL(process.argv[3] ?? "http://127.0.0.1:6080/");
const minutes = Number(process.argv[4] ?? 60);
assert.ok(Number.isSafeInteger(minutes) && minutes > 0, "Provide a positive readiness window in minutes");
const deadline = performance.now() + minutes * 60_000;

while (performance.now() < deadline) {
  const response = await fetch(url, { signal: AbortSignal.timeout(6000) }).catch(() => undefined);
  if (response?.ok) {
    await response.body?.cancel();
    console.log("Note HTTP entry ready, starting editor and archive replay", url.href);
    const replay = fileURLToPath(new URL("./note-text-archive.mjs", import.meta.url));
    const child = Bun.spawn([process.execPath, replay, url.href], { stdout: "inherit", stderr: "inherit" });
    process.exit(await child.exited);
  }
  await response?.body?.cancel();
  assert.notEqual(processPidLivenessV1(owner), "absent", "Canonical Note launch ended before the HTTP entry opened");
  await Bun.sleep(4000);
}
throw Error(`Canonical Note launch remained live without opening its HTTP entry for ${minutes} minutes`);
