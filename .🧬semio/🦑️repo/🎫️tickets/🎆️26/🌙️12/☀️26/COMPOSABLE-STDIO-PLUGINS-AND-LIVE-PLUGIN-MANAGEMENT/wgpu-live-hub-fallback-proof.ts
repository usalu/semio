import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { explicitLiveWgpuHubOriginV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🎫️issued-scope/🟦️.ts";
import cases from "./wgpu-live-hub-fallback.cases.json" with { type: "json" };

const db = new Database(":memory:");
try {
  const expected = db.query(`select case when ?2 or ?3 then null
    when ?1 in ('http://127.0.0.1:8787','http://127.0.0.1:8787/','https://hub.example') then rtrim(?1,'/')
    else null end as origin`);
  for (const row of cases) {
    const observed = explicitLiveWgpuHubOriginV1(row.hub ?? undefined, row.localOnly, row.prepared);
    assert.equal(observed ?? null, row.expected);
    assert.equal(observed ?? null, (expected.get(row.hub, +row.localOnly, +row.prepared) as { origin: string | null }).origin);
  }
} finally {
  db.close();
}
const serve = await Bun.file(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/📜️script.ts", import.meta.url)).text();
assert.match(serve, /fallback = \(\) => configuredOrigin[\s\S]*?readScope: liveWgpuScopeReaderV1\(this.repoRoot, this.invocation, variant, owner\)[\s\S]*?if \(!hub\) return fallback\(\)[\s\S]*?joinAbort.signal.aborted[^\n]*await fallback\(\)/u);
console.log("Live WGPU Hub fallback passed eight explicit, isolated and retained cases");
