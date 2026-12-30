import assert from "node:assert/strict";
import Ajv2020 from "ajv/dist/2020";
import { withManagedPlayV1 } from "../../../../../../../🌎️hub/🧪️tests/🔄️catalog-live/🌐️play/serve.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/🧬️schema/🔣️.json" with { type: "json" };

const cases = await Bun.file(new URL("managed-play.cases.json", import.meta.url)).json();
const ajv = new Ajv2020({ strict: false });
const validateRecord = ajv.compile({ definitions: schema.definitions, $ref: "#/definitions/Record" });
for (const row of cases) {
  const expected = [...row.steps];
  const name = "group-proof-" + row.renderer;
  const hub = "http://127.0.0.1:8282";
  const play = "http://127.0.0.1:6066/?plugin=s";
  const controller = new AbortController();
  const starts: string[][] = [];
  const command = async (args: readonly string[], suppliedHub?: string) => {
    const [verb, codeText, condition] = expected.shift().split(":");
    const code = Number(codeText);
    assert.equal(args[1], verb);
    assert.equal(suppliedHub, verb === "start" ? hub : undefined);
    if (verb === "start") starts.push([...args]);
    if (verb === "start" && condition === "cancel") controller.abort();
    if (verb === "logs") return { code, output: condition === "hub"
      ? "Joined development Hub at " + hub
      : row.renderer === "react" ? "[dev] serving s for agent test at " + play : "WGPU browser ready: " + play };
    const record = {
      version: 1, name: condition === "foreign" ? "foreign" : name,
      phase: verb === "stop" ? "stopped" : verb === "wait" && code === 0 ? "ready" : "starting",
      url: verb === "wait" && code === 0 ? condition === "hub" ? hub : play : null, argv: [], startedAtMs: 1, supervisorPid: 2,
      logFile: null, firstFailure: null, failure: null, heartbeatAtMs: 1, readyAtMs: null, endedAtMs: null, exitCode: null,
    };
    assert(validateRecord(record), JSON.stringify(validateRecord.errors));
    return { code, output: JSON.stringify(record) };
  };
  const exercise = async (url: URL) => {
    assert.equal(url.href, play);
    const step = expected.shift();
    assert(step?.startsWith("exercise"));
    if (step === "exercise:fail") throw Error("mounted check failed");
  };
  const observed = await withManagedPlayV1(command, row.renderer, name, hub, AbortSignal.any([controller.signal, AbortSignal.timeout(1_000)]), exercise)
    .then(() => true, () => false);
  assert.equal(observed, row.success, row.name);
  assert.deepEqual(expected, [], row.name);
  assert.equal(starts[0]?.[2], "@semio-tech/framework-os-dev:dev-s-" + row.renderer + "-prototype");
}
console.log("Managed Play custody matched", cases.length, "cases and the repository supervisor record schema");
