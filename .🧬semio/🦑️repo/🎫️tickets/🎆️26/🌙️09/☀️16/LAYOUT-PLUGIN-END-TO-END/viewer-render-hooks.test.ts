import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { join } from "node:path";

const surface = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface";
const fixture = ["uses_render_work", "begin_render_work", "render_work_demand", "render_with_work_context"];

test("the read-only surface forwards the same retained render inputs as the editor", async () => {
  const [trait, adapter] = await Promise.all([
    Bun.file(join(surface, "👁️artifact-viewer-trait/🦀️.rs")).text(),
    Bun.file(join(surface, "📖️viewer-app/🦀️.rs")).text(),
  ]);
  const oracle = new Database(":memory:");
  try {
    const calls = oracle.query("select 'V.' || value as call from json_each(?)").all(JSON.stringify(fixture));
    const forwarded = [...adapter.matchAll(/V::((?:uses_render_work|begin_render_work|render_work_demand|render_with_work_context))\(/g)]
      .map(([, hook]) => ({ call: "V." + hook }));
    expect(forwarded).toEqual(calls);
    for (const hook of fixture) expect(trait).toContain("fn " + hook + "(");
    expect(trait).toMatch(/type RenderWork:[^;]+ = \(\);/);
    expect(adapter).toContain("type RenderWork = V::RenderWork;");
    expect(adapter).toContain("V::render_with_work_context(work, owner, body_key, source, doc, cfg, view_state, transient, interaction, cx)");
  } finally {
    oracle.close();
  }
});
