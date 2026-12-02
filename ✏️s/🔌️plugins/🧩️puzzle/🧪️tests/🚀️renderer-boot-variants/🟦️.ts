import { expect, test } from "vitest";
import { parseSurfaceAppId } from "@semio-tech/framework";
import { PLAYGROUND_BUILD_TARGETS } from "@semio-tech/s-dev-catalog-ts/generated/playgrounds";
import descriptor from "../../../../../🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/🔣️.json";
import { resolveBootQueryAppRole } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔗️boot-query/🟦️.ts";
import catalog from "../../../../🧑‍💻dev/🧩️catalog/🤖️generated/🚀️playgrounds.json";
import deployed from "../../../../🧑‍💻dev/🧩️catalog/🤖️generated/🎠️playgrounds.json";
import corpus from "../🧫️fixtures/🚀️renderer-boot-variants/🔣️.json";

test("puzzle editor variants and their viewers resolve in all playground catalogs", () => {
  expect(corpus.rows).toHaveLength(4);
  for (const row of corpus.rows) {
    const target = PLAYGROUND_BUILD_TARGETS.find(target => target.variant === row.variant || target.aliases.includes(row.variant));
    expect(target?.pluginId).toBe("puzzle");
    expect(target?.app).toBe(row.appId);
    expect(parseSurfaceAppId(row.appId).role).toBe("editor");
    expect(target?.viewerPath).toBe(row.viewerPath);
    const url = new URL(row.viewerPath, "https://example.test");
    expect(url.searchParams.get("plugin")).toBe(target?.variant);
    expect(resolveBootQueryAppRole(url.search, "editor")).toBe("viewer");
    for (const projection of [catalog, deployed])
      expect(projection.find(entry => entry.variant === target?.variant)?.viewerPath).toBe(row.viewerPath);
    expect(descriptor.manifest.apps.some(app => app.id === row.appId.replace(/#editor$/u, "#viewer"))).toBe(true);
  }
});
