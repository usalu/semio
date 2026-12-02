import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";

const fixtures = JSON.parse(readFileSync(new URL("./result-captions.json", import.meta.url), "utf8"));

for (const { app, caption, settled } of fixtures) {
  test(`${app}: ${caption}`, async () => {
    const ctx = {
      app: APPS[app],
      text: async () => caption,
      caption: Ctx.prototype.caption,
      until: async predicate => await predicate() ? 0 : -1,
    };
    assert.equal(await Ctx.prototype.solved.call(ctx) >= 0, settled);
  });
}
