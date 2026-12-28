// @vitest-environment jsdom
/** 🌊️ The water level: what it floods (against the volume oracle's grid), what is kept and how the control reads in both languages. */
import { afterEach, expect, test } from "vitest";
import { cleanup, fireEvent, render, within } from "@testing-library/react";
import { BufferAttribute, BufferGeometry, DoubleSide, Mesh, MeshBasicMaterial, Raycaster, ShaderLib, Vector3 } from "three";
import fixture from "./🔣️.json" with { type: "json" };
import demo from "../../../../../../../../../../✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🎬️demo/🏔️elevation.json" with { type: "json" };
import oracle from "../../📏️measure/📐️surface/🧪️tests/🔣️.json" with { type: "json" };
import { parseTerrainMeasureGrid } from "../../📏️measure/🟦️.ts";
import { floodTerrainShader, TERRAIN_DRY, type TerrainWaterShader } from "../🎨️material/🟦️.ts";
import { isTerrainWater, terrainFlood, terrainWaterRange, terrainWaterWords, type TerrainWater } from "../🟦️.ts";
import { WorldTerrainWaterControl } from "../🪧️control/🟦️.tsx";

const terrainJson = JSON.stringify({ elevationGrid: oracle.grid });
const grid = parseTerrainMeasureGrid(terrainJson)!;

afterEach(cleanup);

test("the flood below a level is the oracle's volume below it", () => {
  const whole = oracle.cases[0]!;
  const flood = terrainFlood(grid, whole.reference);
  expect(Math.abs(flood.volume / oracle.expected["whole grid"].below - 1)).toBeLessThan(2e-3);
  expect(flood.area).toBeGreaterThan(0);
  expect(terrainFlood(grid, 0)).toEqual({ area: 0, volume: 0 });
  expect(terrainWaterRange(grid)).toEqual(fixture.range);
});

test("only a height or none is kept", () => {
  for (const { view, accepted } of fixture.kept) expect(isTerrainWater(view), JSON.stringify(view)).toBe(accepted);
});

test("the control switches the water on, moves it and reads what it floods", () => {
  for (const locale of ["en", "de"] as const) {
    const words = fixture.panel[locale];
    const chosen: TerrainWater[] = [];
    const control = (level: number | null) => <WorldTerrainWaterControl terrainJson={terrainJson} water={{ level }} onWater={(water) => chosen.push(water)} locale={locale} />;
    const view = render(control(null));
    fireEvent.click(within(view.container).getByRole("checkbox", { name: words.water }));
    expect(chosen.at(-1)).toEqual({ level: fixture.range.initial });
    view.rerender(control(135));
    fireEvent.change(within(view.container).getByRole("slider", { name: words.level }), { target: { value: "150" } });
    expect(chosen.at(-1)).toEqual({ level: 150 });
    const flood = terrainFlood(grid, 135);
    expect(view.container.textContent).toContain(`${words.area}${terrainWaterWords(locale).area(flood.area)}`);
    expect(view.container.textContent).toContain(`${words.volume}${terrainWaterWords(locale).volume(flood.volume)}`);
    view.unmount();
  }
});

test("the material floods exactly the fragments at or below the level, in both terrain materials", () => {
  for (const source of [ShaderLib.basic, ShaderLib.standard]) {
    const level = { value: TERRAIN_DRY };
    const shader: TerrainWaterShader = { uniforms: {}, vertexShader: source.vertexShader, fragmentShader: source.fragmentShader };
    floodTerrainShader(shader, level);
    expect(shader.uniforms.terrainWater).toBe(level);
    expect(shader.vertexShader).toContain("vTerrainHeight = position.z;");
    expect(shader.fragmentShader).toContain("if (vTerrainHeight <= terrainWater)");
  }
});

test("on the demo terrain the ground at or below the level covers exactly the flooded area", () => {
  const demoGrid = parseTerrainMeasureGrid(JSON.stringify({ elevationGrid: demo }))!;
  const { bounds: [west, south, east, north], rowsMillimetres } = demoGrid;
  const rows = [...rowsMillimetres].reverse();
  const [columns, lines] = [rows[0]!.length, rows.length];
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float64Array(rows.flatMap((row, r) => row.flatMap((value, c) => [c, lines - 1 - r, value / 1_000]))), 3));
  geometry.setIndex(Array.from({ length: (columns - 1) * (lines - 1) }, (_, cell) => {
    const at = cell + Math.floor(cell / (columns - 1));
    return [at, at + columns, at + 1, at + 1, at + columns, at + columns + 1];
  }).flat());
  const surface = new Mesh(geometry, new MeshBasicMaterial({ side: DoubleSide }));
  const radians = Math.PI / 180;
  const samples = 240;
  const cell = (6_371_008.8 ** 2) * (east - west) / samples * radians * (north - south) / samples * radians;
  const down = new Vector3(0, 0, -1);
  const ground: (readonly [height: number, area: number])[] = [];
  for (let j = 0; j < samples; j += 1) {
    const latitude = south + (j + 0.5) / samples * (north - south);
    for (let i = 0; i < samples; i += 1) {
      const hit = new Raycaster(new Vector3((i + 0.5) / samples * (columns - 1), (j + 0.5) / samples * (lines - 1), 1e5), down).intersectObject(surface)[0]!;
      ground.push([hit.point.z, cell * Math.cos(latitude * radians)]);
    }
  }
  const range = terrainWaterRange(demoGrid)!;
  for (const level of [range.minimum + 10, 98, (range.minimum + range.maximum) / 2, range.maximum]) {
    const wet = ground.reduce((sum, [height, area]) => height <= level ? sum + area : sum, 0);
    expect(Math.abs(terrainFlood(demoGrid, level).area / wet - 1), `level ${level}`).toBeLessThan(1e-2);
  }
}, 60_000);
