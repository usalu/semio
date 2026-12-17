import { expect, test } from "bun:test";
import { resolve } from "node:path";

test("the retained and live producer schemas reject each other's authored Bun settings", async () => {
  const live = process.cwd();
  const held = "/Users/ueli/.lv/o/3f08/c/c8a62457682e";
  const schema = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧬️schema/📥️install.json";
  const validator = await import(resolve("🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"));
  const [liveSchema, heldSchema, liveConfig, heldConfig] = await Promise.all([
    Bun.file(resolve(live, schema)).json(), Bun.file(resolve(held, schema)).json(),
    Bun.file(resolve(live, "bunfig.toml")).text(), Bun.file(resolve(held, "bunfig.toml")).text(),
  ]);
  const input = (text: string) => ({ install: Bun.TOML.parse(text).install });
  const accepted = (rule: any, text: string) => validator.validateJsonSchemaSubset(rule.$defs.ProducerConfiguration, input(text)).length === 0;
  expect([accepted(liveSchema, liveConfig), accepted(heldSchema, heldConfig), accepted(heldSchema, liveConfig), accepted(liveSchema, heldConfig)]).toEqual([true, true, false, false]);
});
