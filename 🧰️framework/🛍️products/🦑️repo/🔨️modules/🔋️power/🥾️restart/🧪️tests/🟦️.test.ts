import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { createRestartVerifier } from "../🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("./🧫️cases.json", import.meta.url), "utf8"));

for (const row of fixture.cases) {
  test(row.name, async () => {
    const controller = new AbortController();
    const calls: string[] = [];
    const verifier = createRestartVerifier({
      platform: row.platform,
      hostname: () => fixture.hostname,
      now: () => fixture.now,
      async pmset(signal) {
        calls.push("pmset");
        assert.equal(signal, controller.signal);
        if (row.readError) throw Error("command failed");
        return row.pmset;
      },
      async commissioning(signal) {
        calls.push("commissioning");
        assert.equal(signal, controller.signal);
        if (row.readError) throw Error("file missing");
        return { ...fixture.commissioning, ...row.proof };
      },
    });
    if (row.cancelled) controller.abort();
    assert.equal(await verifier(controller.signal), row.expected);
    if (row.cancelled || row.platform === "freebsd") assert.deepEqual(calls, []);
    else assert.deepEqual(calls, [row.platform === "darwin" ? "pmset" : "commissioning"]);
  });
}
