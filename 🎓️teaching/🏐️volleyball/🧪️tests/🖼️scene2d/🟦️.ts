/** 🖼️ The tactics board: the SVG of fixed snapshots equals the golden files, is well-formed XML (saxes parser), places every player where the snapshot says and labels everything for assistive technology.
 * @see ./🐍️.py — re-derives the placements of the golden files with numpy and the standard library XML parser
 * @see ./🥒️.feature — the language-agnostic specification */
// #region 🔌️Adapters
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { SaxesParser } from "saxes";
// #endregion 🔌️Adapters
import { describe, expect, it } from "vitest";
import type { Snapshot } from "../../🧬️schema/🎬️timeline/🟦️.ts";
import { renderSceneSvg, zoneCentres } from "../../🔨️modules/🖼️scene2d/🟦️.ts";
import { COURTS } from "../../🔨️modules/🎥️camera/🟦️.ts";
import { sampleTimeline } from "../../🔨️modules/🎞️snapshot/🟦️.ts";
import { TEXTS, rallyFixture } from "../🧰️scene-support/🧰️.ts";

const here = dirname(fileURLToPath(import.meta.url));
const path = resolve(here, "../../🧫️fixtures/🖼️scene2d/🔣️.json");
type Golden = { cases: { id: string; snapshot: Snapshot; svg: string }[] };

const cases = (): { id: string; snapshot: Snapshot }[] => [
  { id: "indoor-serve-receive", snapshot: sampleTimeline(rallyFixture("indoor"), 0.4, { selectedId: "h6", trailCount: 6, trailStepS: 0.05 }) },
  { id: "indoor-after-contact", snapshot: sampleTimeline(rallyFixture("indoor"), 1.2, { selectedId: "h2" }) },
  { id: "beach", snapshot: sampleTimeline(rallyFixture("beach"), 0.4, { selectedId: "h1" }) },
];
const svgOf = (snapshot: Snapshot): string => renderSceneSvg(snapshot, { texts: TEXTS, lang: "en" });

if (!existsSync(path) || process.env["UPDATE_GOLDEN"]) {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, `${JSON.stringify({ cases: cases().map((c) => ({ ...c, svg: svgOf(c.snapshot) })) }, null, 1)}\n`);
}
const golden = JSON.parse(readFileSync(path, "utf8")) as Golden;

type El = { name: string; attrs: Record<string, string>; text: string };
function parse(svg: string): El[] {
  const parser = new SaxesParser({ xmlns: false }), out: El[] = [], stack: El[] = [];
  parser.on("opentag", (t) => { const e = { name: t.name, attrs: Object.fromEntries(Object.entries(t.attributes).map(([k, v]) => [k, String(v)])), text: "" }; out.push(e); stack.push(e); });
  parser.on("text", (t) => { const top = stack[stack.length - 1]; if (top) top.text += t; });
  parser.on("closetag", () => stack.pop());
  parser.on("error", (e) => { throw e; });
  parser.write(svg).close();
  return out;
}

describe("golden boards", () => {
  for (const c of golden.cases) {
    it(`${c.id} equals its golden SVG`, () => {
      const fresh = cases().find((x) => x.id === c.id)!;
      expect(svgOf(fresh.snapshot)).toBe(c.svg);
    });
  }
});

describe("markup", () => {
  const snap = cases()[0]!.snapshot, els = parse(svgOf(snap));
  const byClass = (cls: string) => els.filter((e) => (e.attrs["class"] ?? "").split(" ").includes(cls));
  it("is well-formed XML with a root image role, title and description", () => {
    expect(els[0]!.name).toBe("svg");
    expect(els[0]!.attrs["role"]).toBe("img");
    expect(els[0]!.attrs["aria-labelledby"]).toBe("vb-title vb-desc");
    expect(els.find((e) => e.attrs["id"] === "vb-title")!.text).toBe(TEXTS.title);
    expect(els.find((e) => e.attrs["id"] === "vb-desc")!.text).toBe(TEXTS.description);
  });
  it("draws twelve labelled players at the snapshot positions (x up the picture is minus y, z right)", () => {
    const players = byClass("vb-player");
    expect(players.length).toBe(12);
    for (const p of snap.players) {
      const el = players.find((e) => e.attrs["id"] === `vb-player-${p.id}`)!;
      expect(el.attrs["aria-label"]).toBe(TEXTS.player(p));
      const [x, y] = el.attrs["transform"]!.replace("translate(", "").replace(")", "").split(" ").map(Number);
      expect(x).toBeCloseTo(p.position.z, 3);
      expect(y).toBeCloseTo(-p.position.x, 3);
    }
  });
  it("marks exactly the selected player and tells teams apart by shape", () => {
    expect(byClass("vb-selected").map((e) => e.attrs["id"])).toEqual(["vb-player-h6"]);
    const home = els.filter((e) => e.attrs["id"]?.startsWith("vb-player-h")), away = els.filter((e) => e.attrs["id"]?.startsWith("vb-player-a"));
    expect(home.length).toBe(6);
    expect(away.length).toBe(6);
    const svg = svgOf(snap);
    expect(svg.match(/<circle r="0.46"/g)!.length).toBe(6);
    expect(svg.match(/<rect x="-0.46"/g)!.length).toBe(6);
  });
  it("has unique ids and a title element in every labelled group", () => {
    const ids = els.map((e) => e.attrs["id"]).filter(Boolean);
    expect(new Set(ids).size).toBe(ids.length);
    for (const g of els.filter((e) => e.name === "g" && e.attrs["role"] === "img")) expect(g.attrs["aria-label"]!.length).toBeGreaterThan(0);
  });
  it("draws six zones, the net, an arrow, a guide of each status and the ball", () => {
    expect(byClass("vb-zone").map((e) => e.text)).toEqual(["1", "2", "3", "4", "5", "6"]);
    expect(els.some((e) => e.attrs["id"] === "vb-net")).toBe(true);
    expect(byClass("vb-movement").length).toBe(1);
    expect(byClass("vb-ball").length).toBe(2);
    const g = snap.guides.length;
    expect(byClass("vb-guide").length).toBe(g);
    expect(byClass("vb-fault").length + byClass("vb-ok").length).toBe(g);
    expect(byClass("vb-trail").length).toBe(1);
    expect(els.find((e) => e.attrs["id"] === "vb-ball")!.attrs["aria-label"]).toBe(TEXTS.ball(snap.ball.position.y));
  });
  it("beach courts have no zones and no attack lines", () => {
    const beach = parse(svgOf(cases()[2]!.snapshot));
    expect(beach.filter((e) => (e.attrs["class"] ?? "").includes("vb-zone")).length).toBe(0);
    expect(beach.filter((e) => (e.attrs["class"] ?? "").includes("vb-attack")).length).toBe(0);
    expect(parse(svgOf(cases()[0]!.snapshot)).filter((e) => (e.attrs["class"] ?? "").includes("vb-attack")).length).toBe(2);
  });
  it("escapes text and prefixes ids so several boards share a page", () => {
    const svg = renderSceneSvg(snap, { texts: { ...TEXTS, title: "A & B <c>" }, idPrefix: "x" });
    expect(svg).toContain("A &amp; B &lt;c&gt;");
    expect(svg).toContain('id="x-player-h1"');
    expect(parse(svg).length).toBeGreaterThan(10);
  });
  it("the viewBox follows the court: 9 m wide by 18 m long plus padding", () => {
    const vb = els[0]!.attrs["viewBox"]!.split(" ").map(Number);
    expect(vb[2]).toBeCloseTo(COURTS.indoor.widthM + 4.4, 6);
    expect(vb[3]).toBeCloseTo(COURTS.indoor.lengthM + 4.4, 6);
  });
  it("zone centres are numbered 1 back right to 6 back middle", () => {
    const z = zoneCentres(COURTS.indoor);
    expect(z.map((c) => c.zone)).toEqual([1, 2, 3, 4, 5, 6]);
    expect(z[0]!.z).toBeGreaterThan(0);
    expect(z[3]!.z).toBeLessThan(0);
    expect(z[1]!.x).toBeGreaterThan(z[0]!.x);
  });
});
