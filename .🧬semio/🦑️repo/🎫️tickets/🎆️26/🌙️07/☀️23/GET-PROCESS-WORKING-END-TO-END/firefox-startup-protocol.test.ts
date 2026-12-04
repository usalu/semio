/** 🧪 Refuses failed Firefox startup commands before scenario execution. */
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { firefoxStartupCommandV1 } from "./firefox-startup-protocol";
const phases = ["session-new", "session-subscribe", "context-tree", "viewport", "user-preload", "hmr-preload", "navigate"];
for (const failed of phases) {
  const calls: string[] = [];
  const send = async (method: string) => {
    calls.push(method);
    return method === failed ? { type: "error", error: "invalid argument", message: "rejected" } : { type: "success", result: {} };
  };
  let scenario = false;
  try {
    for (const phase of phases) await firefoxStartupCommandV1(send, phase, phase, {});
    scenario = true;
  } catch (error) {
    assert.equal((error as Error).message, `${failed}: rejected`);
  }
  assert.equal(scenario, false);
  assert.deepEqual(calls, phases.slice(0, phases.indexOf(failed) + 1));
}
for (const invalid of [{ error: "timeout" }, null, {}, { type: "success", result: null }, { type: "unknown", result: {} }, { result: {} }]) {
  await assert.rejects(() => firefoxStartupCommandV1(async () => invalid, "navigate", "navigate", {}));
}
const source = readFileSync(new URL("./verify-process-firefox-bidi.ts", import.meta.url), "utf8");
assert.ok(source.indexOf('await startupCall("preview-refresh"') < source.indexOf('hubReceipt = componentReceipt('));
assert.ok(source.indexOf('await startupCall("preview-refresh"') < source.indexOf('roboticReceipt = componentReceipt('));
assert.ok(source.indexOf('startupProfile = path') < source.indexOf('writeFileSync(join(path, "user.js")'));
const exitHandler = source.slice(source.indexOf('firefox.on("exit", (code, signal)'), source.indexOf('const ws = await startupCall("connect"'));
assert.ok(exitHandler.indexOf('cpSync(crashDir') < exitHandler.indexOf('if (startupPhase) startupFailed'));
assert.ok(exitHandler.includes('catch (error)'));
console.log("Firefox startup protocol tests passed");
