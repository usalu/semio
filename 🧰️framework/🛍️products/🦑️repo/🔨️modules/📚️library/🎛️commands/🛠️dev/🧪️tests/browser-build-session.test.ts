import { expect, test } from "bun:test";
import Ajv from "ajv";
import { refreshPlaygroundSessionPublicationV1 } from "../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🟦️.ts";
import schema from "./browser-build-session.schema.json" with { type: "json" };
import { withBrowserBuildCatalogV1 } from "../🟦️.ts";
import fixture from "./browser-build-session.json" with { type: "json" };

test("browser builds stage their selected catalog session before the build", async () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  for (const row of fixture.cases) {
    const env: Record<string, string | undefined> = { SEMIO_PLUGIN_CATALOG: row.catalog ?? undefined };
    const events: string[] = [];
    const result = await withBrowserBuildCatalogV1(env, async () => { events.push("select"); return row.resolved; }, async () => { events.push("build:" + env.SEMIO_PLUGIN_CATALOG); return "done"; }, async () => { events.push("prepare:" + env.SEMIO_PLUGIN_CATALOG); });
    expect(result).toBe("done");
    expect(events).toEqual(row.events);
    expect(env.SEMIO_PLUGIN_CATALOG ?? null).toBe(row.after);
  }
});

test("a refused session prevents build and restores the selected catalog", async () => {
  const env: Record<string, string | undefined> = {};
  let built = false;
  await expect(withBrowserBuildCatalogV1(env, async () => "/catalog/current", async () => { built = true; }, async () => { throw Error("session unavailable"); })).rejects.toThrow("session unavailable");
  expect(built).toBe(false);
  expect(env.SEMIO_PLUGIN_CATALOG).toBeUndefined();
});


test("the canonical session refresh preserves a matching retained projection", async () => {
  const current = { entries: [], playgrounds: [] };
  let published = 0;
  expect(await refreshPlaygroundSessionPublicationV1(current, async () => current, async () => { published++; })).toBe(false);
  expect(published).toBe(0);
  expect(await refreshPlaygroundSessionPublicationV1(current, async () => undefined, async () => { published++; })).toBe(true);
  expect(published).toBe(1);
});
