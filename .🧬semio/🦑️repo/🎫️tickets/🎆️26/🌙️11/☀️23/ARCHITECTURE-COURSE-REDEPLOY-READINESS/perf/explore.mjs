import { open, sleep } from "./lib.mjs";
const s = await open("desktop", { network: false, cpu: 1 });
await s.goto();
await s.page.waitForSelector("[data-layered-overview]", { state: "attached", timeout: 60000 }); await sleep(5000);
await sleep(3000);
console.log(await s.page.evaluate(() => {
  const att = (e) => e.tagName.toLowerCase() + [...e.attributes].filter((a) => a.name.startsWith("data-") || a.name === "role" || a.name === "aria-label").map((a) => `[${a.name}=${a.value.slice(0, 30)}]`).join("");
  const out = [];
  out.push("cells: " + [...document.querySelectorAll("[data-layered-card]")].map((e) => e.dataset.layeredCell).join(","));
  out.push("overview: " + att(document.querySelector("[data-layered-overview]")));
  out.push("buttons: " + [...document.querySelectorAll("button,a,input")].slice(0, 60).map((e) => att(e) + ":" + (e.textContent || e.getAttribute("aria-label") || "").trim().slice(0, 25)).join("\n  "));
  out.push("canvas: " + document.querySelectorAll("canvas").length + " svg: " + document.querySelectorAll("svg").length + " animations: " + document.getAnimations().length);
  return out.join("\n");
}));
await s.browser.close();
