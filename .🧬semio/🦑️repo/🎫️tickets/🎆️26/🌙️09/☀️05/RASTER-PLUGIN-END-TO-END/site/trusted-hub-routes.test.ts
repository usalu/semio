import { expect, test } from "bun:test";
import { HUB_PLUGIN_MODULE_ROUTE, HUB_SAME_ORIGIN_MOUNT } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🟦️.ts";
import scoped from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🛰️scoped-proxy/🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./trusted-hub-routes.json" with { type: "json" };

test("the published hub module routes match the scoped proxy's existing mount", () => {
  expect(HUB_SAME_ORIGIN_MOUNT).toBe(fixture.hubMount);
  expect(HUB_PLUGIN_MODULE_ROUTE).toBe(fixture.moduleRoute);
  expect(HUB_SAME_ORIGIN_MOUNT + HUB_PLUGIN_MODULE_ROUTE).toBe(fixture.scopedRoute);
  expect(scoped.$defs.Policy.const.mount).toBe(fixture.scopedRoute);
  const oldOrigin = new URL("https://image.semio-tech.com/");
  const candidate = new URL(fixture.scopedRoute, oldOrigin);
  expect(candidate.origin).toBe(oldOrigin.origin);
});
