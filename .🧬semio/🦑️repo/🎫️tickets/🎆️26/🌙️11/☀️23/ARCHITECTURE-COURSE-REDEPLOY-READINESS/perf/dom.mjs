import { open, sleep } from "./lib.mjs";
const s = await open("mobile", { origin: process.env.PERF_ORIGIN, network: false, cpu: 1 });
await s.goto(); await sleep(6000);
console.log(await s.page.evaluate(() => JSON.stringify({ overview: !!document.querySelector("[data-layered-overview]"), cells: document.querySelectorAll("[data-layered-card]").length, attrs: [...new Set([...document.querySelectorAll("[data-layered-overview],[data-layered-overlay],[data-course-grid]")].map(e => e.tagName + " " + [...e.attributes].map(a => a.name).join(",")))], kids: [...document.querySelector("[data-layered-overlay]").children].slice(0,3).map(e => e.tagName + " " + [...e.attributes].map(a => a.name).join(",")), n: document.querySelectorAll("[data-layered-overlay] *").length })));
await s.page.screenshot({ path: "/tmp/dom.png" });
await s.browser.close();
