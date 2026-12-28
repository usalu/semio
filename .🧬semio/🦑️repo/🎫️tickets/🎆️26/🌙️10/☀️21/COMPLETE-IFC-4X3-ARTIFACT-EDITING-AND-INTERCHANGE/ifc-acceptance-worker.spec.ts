import { resolve } from "node:path";
import { createRequire } from "node:module";
import type { Page } from "@playwright/test";

const { expect, test } = createRequire(resolve("🏢️semio-tech/🎡️play/🔨️modules/🧪️e2e/🎚️config/🟦️.ts"))("@playwright/test");

test("the project-owned runner executes an actual Chromium worker", async ({ page }: { page: Page }) => {
  await page.goto("data:text/html,<main><h1>IFC editor acceptance</h1></main>");
  await expect(page.getByRole("heading", { name: "IFC editor acceptance" })).toBeVisible();
});
