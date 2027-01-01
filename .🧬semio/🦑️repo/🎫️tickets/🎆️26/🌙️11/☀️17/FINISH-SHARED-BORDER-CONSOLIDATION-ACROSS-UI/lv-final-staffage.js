/** 🔭️ Final staffage live gate without the frame shim: every route and view, a reading counts only when no shared border is pending. */
import * as h from "./staffage-helpers.js";
import { probe } from "./border-gap-probe.js";
const routes = ["", "all", "animals", "humans/walking-commuter", "animals/domestic-cat", "furniture/cafe-chair", "appliances/circulation-pump", "collections", "collections/street-life", "compare", "playground"];
const settle = async () => { for (let i = 0; i < 40 && document.querySelector("[data-shared-border-pending]"); i++) await h.sleep(50); };
const read = async (label) => {
  let out = "";
  for (let k = 0; k < 4; k++) {
    await settle();
    const inspect = location.search.includes("inspect") || window.__sharedBorderTraces !== undefined;
    const r = probe({ includeElements: inspect });
    out = `${label} w${innerWidth} count=${r.count} pending=${!!r.pending} edges=${r.edges}` + r.violations.slice(0, 4).map(v => `\n   ${v.distance} ${v.at} ${v.a.slice(0, 90)} || ${v.b.slice(0, 90)}`).join("");
    if (inspect) for (const v of r.violations.slice(0, 4)) {
      const blocks = v.elements.map(node => {
        const path = [];
        for (let el = node, i = 0; el && i < 7; el = el.parentElement, i++) {
          const {x,y,width,height} = el.getBoundingClientRect();
          path.push(`${el.localName} ${el.getAttribute("slot") ?? ""} [${x},${y},${width},${height}] ${el.className} ${el.getAttribute("data-shared-border-attached") ?? ""}`);
        }
        return path.join(" | ");
      });
      const coords = v.at.match(/([\d.]+)\/([\d.]+) span ([\d.]+)-([\d.]+)/);
      if (coords && v.axis === "horizontal") {
        const [,a,b,c,d] = coords.map(Number);
        blocks.push(document.elementsFromPoint((c+d)/2,(a+b)/2).slice(0,8).map(el => `${el.localName} ${el.className} ${el.textContent?.trim().slice(0,32)}`).join(" | "));
      }
      out += "\n    audit " + blocks.join("\n    audit ");
    }
    if (!r.pending) break;
    if (k === 3) out += [...document.querySelectorAll("[data-shared-border-pending]")].map(node => {
      const { width, height } = node.getBoundingClientRect();
      return `\n   pending ${node.tagName}:${node.className} ${width}x${height}`;
    }).join("");
    await h.sleep(800);
  }
  return out;
};
export const rows = [];
export async function inspectSeasonTitle() {
  rows.length = 0;
  for (let attempt = 0; !document.title.includes("27 October, Zurich"); attempt++) {
    if (attempt === 150) throw new Error(`The seasonal title did not settle. Current title: ${document.title}. Route: ${location.hash}`);
    await h.sleep(200);
  }
  rows.push(document.title);
}
export async function runAll(only) {
  rows.length = 0;
  for (const route of routes) {
    if (only && !only.includes(route || "overview")) continue;
    location.hash = "#/" + route;
    const ready = route === "" ? '[data-page="overview"], [data-layered-overview]' :
      route === "collections/street-life" ? '[data-page="collections"] [data-staffage-results][aria-label*="street" i]' :
      ["all", "collections", "compare", "playground"].includes(route) ? `[data-page="${route}"]` : null;
    if (ready) {
      for (let attempt = 0; !document.querySelector(ready); attempt++) {
        if (attempt === 150) throw new Error(`The ${route || "overview"} view did not mount at ${location.hash}`);
        await h.sleep(200);
      }
    }
    await h.sleep(600);
    rows.push(await read(route || "overview"));
    if (route === "playground") {
      const area = document.querySelector('[data-page="playground"]');
      const settings = [...area.querySelectorAll("details")].find(node => node.querySelector("summary")?.textContent === "Scene settings");
      if (settings) {
        const summary = settings.querySelector("summary");
        summary.click();
        await h.sleep(500);
        if (!settings.open) throw new Error("Scene settings failed to open");
        const pane = settings.closest("[data-staffage-scroll]");
        if (pane && getComputedStyle(pane).overflowY === "auto" && pane.scrollHeight > pane.clientHeight) {
          pane.scrollTop = pane.scrollHeight;
          rows.push(await read("playground-settings-scrolled"));
          pane.scrollTop = 0;
        } else rows.push(await read("playground-settings-open"));
        summary.click();
        await h.sleep(500);
        if (settings.open) throw new Error("Scene settings failed to fold");
        rows.push(await read("playground-settings-folded"));
      }
    }
    if (route === "collections") { const p = document.querySelector('[data-page="collections"]'); if (p) p.scrollTop = p.scrollHeight; await h.sleep(600); rows.push(await read("collections-bottom")); }
    if (route.includes("/") && !route.startsWith("collections/")) for (const name of ["Three views", "3D model"]) {
      const b = [...document.querySelectorAll("[role=radio]")].find(x => x.textContent.trim() === name && !x.closest("[inert]") && x.getBoundingClientRect().width);
      if (!b) { rows.push(`${route} ${name} no radio`); continue; }
      b.click();
      await h.sleep(2500);
      if (name === "3D model") for (let i = 0; i < 40 && !document.querySelector("[data-model-stage]"); i++) await h.sleep(500);
      if (name === "3D model") await h.sleep(7000);
      rows.push(await read(`${route} ${name}` + (name === "3D model" ? " stage=" + document.querySelector("[data-model-stage]")?.dataset.state : "")));
    }
  }
  window.__sd = true;
}
