import { beforeEach, describe, expect, it } from "vitest";
import { installEffectProbe } from "./effect-probe.mjs";

const sleep = ms => new Promise(r => setTimeout(r, ms));
const fire = (type, init = {}) => window.dispatchEvent(new MouseEvent(type, { bubbles: true, ...init }));
const key = type => window.dispatchEvent(new KeyboardEvent(type, { bubbles: true, key: "x" }));

Object.defineProperty(HTMLElement.prototype, "innerText", { configurable: true, get() { return this.textContent; } });

Object.defineProperty(HTMLElement.prototype, "getClientRects", { configurable: true, value() { return [{}]; } });

Object.defineProperty(HTMLElement.prototype, "getBoundingClientRect", { configurable: true, value() { return { height: 1, width: 1, x: 0, y: 0 }; } });

beforeEach(() => {
  delete window.__fx; delete window.__cam; document.body.innerHTML = "";
  installEffectProbe();
});

describe("effect probe", () => {
  it("reports the time from the input to the first matching paint on the page clock, not the polling interval", async () => {
    document.body.innerHTML = `<div id=out>old</div>`;
    window.__fx.arm({ changed: "#out" });
    fire("pointerup");
    await sleep(80);
    document.getElementById("out").textContent = "new";
    const r = await window.__fx.wait(2000);
    expect(r.fired).toBe(true);
    expect(r.ms).toBeGreaterThanOrEqual(70);
    expect(r.ms).toBeLessThan(200);
    expect(r.matchMs).toBeLessThanOrEqual(r.ms);
  });

  it("ignores matches before the input and times only the first effect of the single interaction", async () => {
    document.body.innerHTML = `<div id=out>old</div>`;
    window.__fx.arm({ changed: "#out" });
    document.getElementById("out").textContent = "early";
    await sleep(40);
    fire("pointerup");
    await sleep(60);
    document.getElementById("out").textContent = "late";
    const r = await window.__fx.wait(2000);
    expect(r.fired).toBe(true);
    expect(r.ms).toBeGreaterThanOrEqual(50);
    await sleep(120);
    document.getElementById("out").textContent = "later";
    expect((await window.__fx.wait(50)).ms).toBe(r.ms);
  });

  it("returns not fired when nothing matches before the timeout", async () => {
    window.__fx.arm({ text: "never shown" });
    fire("pointerup");
    const r = await window.__fx.wait(120);
    expect(r).toMatchObject({ fired: false, ms: -1 });
  });

  it("anchors on pointerdown, pointerup, move or keydown as asked", async () => {
    const run = async (from, events) => {
      document.body.innerHTML = `<div id=out>0</div>`; window.__fx.arm({ changed: "#out" }, { from });
      for (const e of events) { e(); await sleep(60); }
      document.getElementById("out").textContent = "1";
      return window.__fx.wait(1000);
    };
    const release = await run("release", [() => fire("pointerdown"), () => fire("pointerup")]);
    const down = await run("down", [() => fire("pointerdown"), () => fire("pointerup")]);
    const move = await run("move", [() => fire("pointermove"), () => fire("pointerup")]);
    const keyed = await run("release", [() => key("keydown")]);
    expect(down.ms).toBeGreaterThan(release.ms + 40);
    expect(move.ms).toBeGreaterThan(release.ms + 40);
    expect(release.downMs).toBeGreaterThan(release.ms + 40);
    expect(keyed.ms).toBeGreaterThanOrEqual(55);
  });

  it("evaluates the declarative spec: pressed, text, exists, metric against base, selection, newRow, any", async () => {
    document.body.innerHTML = `<button aria-pressed=false>Artifact</button><div role=tree><button>Nodes (3)</button></div><div id=insp></div>`;
    const btn = document.querySelector("button");
    window.__fx.arm({ pressed: "Artifact", metric: { name: "groupCount", arg: "Nodes", op: "eq", n: { base: 1 } }, text: "ready" });
    fire("pointerup");
    btn.setAttribute("aria-pressed", "true");
    await sleep(40);
    expect((await window.__fx.wait(60)).fired).toBe(false);
    window.__fx.arm({ pressed: "Artifact", metric: { name: "groupCount", arg: "Nodes", op: "eq", n: { base: 1 } }, text: "ready" });
    fire("pointerup");
    btn.setAttribute("aria-pressed", "true");
    document.querySelector("[role=tree] button").textContent = "Nodes (4)";
    document.body.append(Object.assign(document.createElement("p"), { textContent: "ready" }));
    expect((await window.__fx.wait(500)).fired).toBe(true);

    document.body.innerHTML = `<div role=tree><div role=treeitem>1 A Load</div></div>`;
    window.__fx.arm({ any: [{ gone: "A Load" }, { newRow: { sel: "[role=treeitem]", re: " Load$" } }] });
    fire("click");
    const row = Object.assign(document.createElement("div"), { textContent: "2 B Load" }); row.setAttribute("role", "treeitem");
    document.querySelector("[role=tree]").append(row);
    expect((await window.__fx.wait(500)).fired).toBe(true);
  });

  it("fires on text that appears after the input, not on text that was already there", async () => {
    document.body.innerHTML = `<p>Updating results</p>`;
    window.__fx.arm({ appears: "Updating results" });
    key("keydown");
    await sleep(30);
    expect((await window.__fx.wait(60)).fired).toBe(false);
    window.__fx.arm({ appears: "Updating results" });
    document.body.innerHTML = `<p>Converged</p>`;
    key("keydown");
    await sleep(30);
    document.body.innerHTML = `<p>Updating results</p>`;
    expect((await window.__fx.wait(500)).fired).toBe(true);
  });

  it("reads the Inspection selection like the matrix harness does", async () => {
    document.body.innerHTML = `<div id="framework.panelTab.framework.panel.inspection"><div role=tree id=t>Schema | Nodes 3</div></div>`;
    const t = document.getElementById("t");
    window.__fx.arm({ sel: { op: "picked" } });
    fire("pointerup");
    t.textContent = "Schema Nodes 3";
    await sleep(30);
    expect((await window.__fx.wait(60)).fired).toBe(false);
    window.__fx.arm({ sel: { op: "gte", n: 2 } });
    fire("pointerup");
    t.textContent = "2 selected";
    expect((await window.__fx.wait(500)).fired).toBe(true);
  });

  it("uses the camera probe draw time for canvas effects", async () => {
    window.__cam = { paint: null, frame: null, arm() { this.paint = null; this.frame = null; } };
    window.__fx.arm({ drew: true });
    fire("pointerdown"); fire("pointerup");
    await sleep(50);
    window.__cam.paint = performance.now();
    window.__cam.frame = window.__cam.paint + 4;
    const r = await window.__fx.wait(1000);
    expect(r.fired).toBe(true);
    expect(r.ms).toBeGreaterThanOrEqual(45);
    expect(r.ms).toBeLessThan(150);
  });
});
