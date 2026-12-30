import assert from "node:assert/strict";
import { resolve } from "node:path";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import { launchPackedBrowserV1 } from "./wfc-packed-launch.ts";

const { firefox } = await loadPlaywrightV1(resolve(import.meta.dir, "../../../../../../..")) as typeof import("playwright");
const browser = await launchPackedBrowserV1(firefox, "firefox");
try {
  const context = await browser.newContext();
  try {
    const page = await context.newPage();
    page.setDefaultTimeout(5000);
    await page.goto("data:text/html,<title>isolated-control</title><button onclick='this.textContent=%22clicked%22'>ready</button>", { timeout: 5000 });
    assert.equal(await page.title(), "isolated-control");
    await page.getByRole("button").click();
    assert.equal(await page.getByRole("button").textContent(), "clicked");
    console.log("nonpersistent Firefox control passed");
  } finally { await context.close(); }
} finally { await browser.close(); }
