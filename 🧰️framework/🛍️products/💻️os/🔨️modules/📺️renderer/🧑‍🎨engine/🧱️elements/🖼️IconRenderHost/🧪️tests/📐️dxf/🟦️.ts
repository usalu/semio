// @vitest-environment node
/** 📐️ DXF drawings, read back and audited by ezdxf. */
import { describe, expect, it } from "vitest";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import fixture from "../🧫️fixtures/📐️dxf/🔣️.json";
import { writeIconDxf } from "../../📤️export/📐️dxf/🟦️.ts";
import { writeSvg } from "../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/📤️svg/🟦️.ts";

const ORACLE = fileURLToPath(new URL("./🐍️.py", import.meta.url));

function read(drawings: readonly Uint8Array[]) {
  const folder = mkdtempSync(join(tmpdir(), "semio-dxf-"));
  try {
    const files = drawings.map((bytes, index) => {
      const file = join(folder, `${index}.dxf`);
      writeFileSync(file, bytes);
      return file;
    });
    return JSON.parse(execFileSync("uv", ["run", "--script", ORACLE, ...files], { encoding: "utf8" })) as { audit: string[]; linetypes: Record<string, number[]>; layers: Record<string, unknown>; entities: { type: string; layer: string }[] }[];
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

describe("Icon DXF export", () => {
  it("draws every fixture as CAD entities that pass the audit", () => {
    const summaries = read(fixture.drawings.map((sample) => writeIconDxf(sample.svg)));
    for (const [index, sample] of fixture.drawings.entries()) expect(summaries[index], sample.name).toEqual(sample.expected);
  }, 120_000);

  it("retains nested stroke opacity while clipping to the sheet", () => {
    const svg = '<svg width="10mm" height="10mm" viewBox="0 0 10 10"><g opacity="0.5" fill="none"><path d="M-5,5L15,5" stroke="#ff0000" stroke-opacity="0.5"/></g></svg>';
    const [drawing] = read([writeIconDxf(svg)]);
    expect(drawing!.audit).toEqual([]);
    expect(drawing!.entities).toMatchObject([{ type: "LWPOLYLINE", color: "#ff0000", opacity: 0.25, points: [[0, 5], [10, 5]] }]);
  }, 120_000);

  it("scales authored dash patterns to millimetres", () => {
    const svg = '<svg width="10mm" height="10mm" viewBox="0 0 20 20"><path d="M0,10L20,10" fill="none" stroke="#ff0000" stroke-dasharray="6 2"/></svg>';
    const [drawing] = read([writeIconDxf(svg)]);
    expect(drawing!.audit).toEqual([]);
    expect(drawing!.linetypes).toEqual({ DASHED: [3, -1] });
  }, 120_000);

  it("keeps disjoint filled loops as separate outer boundaries", () => {
    const svg = '<svg width="10mm" height="10mm" viewBox="0 0 10 10"><path d="M1,1L3,1L3,3L1,3ZM7,7L9,7L9,9L7,9Z" fill="#ff0000"/></svg>';
    const [drawing] = read([writeIconDxf(svg)]);
    expect(drawing!.audit).toEqual([]);
    expect(drawing!.entities).toMatchObject([{ type: "HATCH", loops: [{ hole: false }, { hole: false }] }]);
  }, 120_000);

  it("is deterministic", () => {
    const build = () => Buffer.from(writeIconDxf(fixture.drawings[1]!.svg));
    expect(build().equals(build())).toBe(true);
  });

  it.each(fixture.rejected)("refuses markup it would draw wrongly: %s", (markup) => {
    expect(() => writeIconDxf(markup)).toThrow();
  });

  it("layers every section the drawing writer emits by line class and source layer", async () => {
    const paint = { color: "#336699", opacity: 0.5 };
    const loop = [[[-10, -10], [10, -10], [10, 10]] as [number, number][]];
    const chain = [{ points: [[-10, 0], [0, 5], [10, 0]] as [number, number][], closed: false }];
    const svg = await writeSvg(
      {
        width: 200,
        height: 100,
        millimetres: [200, 100],
        targets: [{ name: "Walls", color: "#000000", width: 1 }],
        grouped: true,
        background: paint,
        fills: [{ target: 0, paint, depth: 0, loops: loop }],
        fillOpacity: 0.5,
        caps: [{ target: 0, paint, loops: loop }],
        hatches: [{ target: 0, paint, loops: [[[-5, -5], [5, 5]]] }],
        hatchWidth: 0.25,
        lines: (["hidden-lines", "visible-lines", "outline-lines", "section-lines"] as const).map((section) => ({ section, style: { color: "#000000", width: 1, dashed: section === "hidden-lines" }, chains: [chain] })),
        easing: 2,
      },
      { due: () => false, pause: async () => {} } as Parameters<typeof writeSvg>[1],
    );
    const [drawing] = read([writeIconDxf(svg)]);
    expect(drawing!.audit).toEqual([]);
    expect(Object.keys(drawing!.layers).sort()).toEqual(["BACKGROUND", "CUT-Walls", "FILL-Walls", "HIDDEN-Walls", "OUTLINE-Walls", "VISIBLE-Walls"]);
    expect(drawing!.entities.map((entity) => entity.type).filter((type) => type === "HATCH")).toHaveLength(3);
    expect(drawing!.entities).toHaveLength(8);
  }, 120_000);
});
