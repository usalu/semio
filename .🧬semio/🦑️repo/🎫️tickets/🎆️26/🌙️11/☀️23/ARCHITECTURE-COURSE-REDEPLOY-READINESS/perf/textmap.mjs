import { open, sleep } from "./lib.mjs";
const [profile, origin] = process.argv.slice(2);
const s = await open(profile, { origin, network: false, cpu: 1 });
await s.goto(); await sleep(5000);
console.log(JSON.stringify(await s.page.evaluate(() => {
  const app = document.querySelector(".course-app");
  const count = (e) => { const w = document.createTreeWalker(e, NodeFilter.SHOW_TEXT); let n = 0; while (w.nextNode()) if (w.currentNode.textContent.trim()) n++; return n; };
  const out = [...app.children].map((c) => ({ tag: c.tagName, cls: String(c.className).slice(0, 50), slot: c.getAttribute("data-slot"), texts: count(c), nodes: c.querySelectorAll("*").length }));
  return { total: count(app), out, root: document.getElementById("semio-first-view") ? "view still" : "view gone" };
}), null, 1));
await s.browser.close();
