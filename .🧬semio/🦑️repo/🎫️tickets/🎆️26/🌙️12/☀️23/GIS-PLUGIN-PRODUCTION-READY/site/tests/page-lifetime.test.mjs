/** 🧪 Runs the GIS page lifecycle sequences against the runtime event dispatcher. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const cases = JSON.parse(readFileSync(new URL("./page-lifetime.json", import.meta.url), "utf8"));

for (const fixture of cases) {
  test(fixture.name, async () => {
    const { onGisPageExit } = await import("../../../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🌍️gis/🚀️entry/📴️lifetime/🟦️.ts");
    const page = new EventTarget();
    let calls = 0;
    const remove = onGisPageExit(page, () => { calls += 1; });
    assert.deepEqual(fixture.persisted.map((persisted, index) => {
      page.dispatchEvent(Object.assign(new Event("pagehide"), { persisted }));
      if (index === fixture.removeAfter) remove();
      return calls;
    }), fixture.calls);
  });
}
