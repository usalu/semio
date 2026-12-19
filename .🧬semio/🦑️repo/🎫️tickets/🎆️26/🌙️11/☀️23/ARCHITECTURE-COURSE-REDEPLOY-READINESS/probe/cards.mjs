import { createRequire } from "node:module";
const require = createRequire(process.argv[2]);
const { chromium } = require("@playwright/test");
const b = await chromium.launch();
const p = await (await b.newContext({ viewport: { width: 1280, height: 800 }, locale: "en-GB" })).newPage();
await p.goto("http://127.0.0.1:6063/"); await p.waitForTimeout(3000);
for (const h of ["", "learner", "badges", "quizzes"]) { await p.evaluate((x) => (location.hash = x), h); await p.waitForTimeout(1200);
 console.log(JSON.stringify(h), await p.evaluate(() => [...document.querySelectorAll('[data-course-grid][data-grid-active] > [data-layered-overview] [data-layered-card]')].map(e => e.getAttribute("data-layered-card")).join(","))); }
await b.close();
