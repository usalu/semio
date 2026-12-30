/** 🖼️ Screenshots the harness's `?social` page into the module's `🌐️public/og.png`; the harness server must be running. */
import { resolve, join } from "node:path";
import { chromium } from "playwright";

const repo = resolve(import.meta.dirname, ...Array(8).fill(".."));
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1200, height: 630 } });
await page.goto("http://127.0.0.1:6198/?social", { waitUntil: "networkidle" });
await page.screenshot({ path: join(repo, "🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🌐️public/og.png") });
await browser.close();
