import { expect, test } from "bun:test";
import Ajv from "ajv";
import { existsSync } from "node:fs";
import { firefox, webkit } from "playwright";
import cases from "./playwright-engine.json" with { type: "json" };
import schema from "./playwright-engine.schema.json" with { type: "json" };
import { launchAcceptanceBrowserV1, selectAcceptanceBrowserV1 } from "./playwright-engine.ts";

test("explicit engines never fall back, while default retains the Chrome fallback", () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  for (const row of cases) {
    const run = () => selectAcceptanceBrowserV1(row.selection ?? undefined, row.platform, row.available, row.chrome);
    if (row.expected === "invalid" || row.expected === "missing") expect(run, JSON.stringify(row)).toThrow(row.expected === "invalid" ? "Invalid" : "not installed");
    else expect(run(), JSON.stringify(row)).toEqual(row.expected === "chrome" ? { engine: "chromium", channel: "chrome" } : { engine: row.expected });
  }
});

test("an absent managed engine fails before launch", async () => {
  const missing = ([ ["webkit", webkit], ["firefox", firefox] ] as const).find(([, browser]) => !existsSync(browser.executablePath()));
  if (!missing) return;
  await expect(launchAcceptanceBrowserV1({ SEMIO_PLAYWRIGHT_ENGINE: missing[0] })).rejects.toThrow("not installed");
});
