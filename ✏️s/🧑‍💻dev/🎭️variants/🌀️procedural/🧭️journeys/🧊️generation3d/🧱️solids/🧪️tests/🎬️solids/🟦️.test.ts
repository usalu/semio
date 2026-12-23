/** 🧪️ Offline laws of the solid modelling journeys: every number the journeys expect equals what manifold-3d, three or a committed oracle fixture of the flow extension gives; the suite, its matrix and its files agree with the journey laws. No browser runs here.
 * @see ./🧬️schema/🔣️.json */
import Ajv2020 from "ajv/dist/2020.js";
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import loadManifold from "manifold-3d";
import { LineCurve3, TorusGeometry, Vector3 } from "three";
import { findWorkspaceRoot } from "@semio-tech/process/routing";
import { admitMatrixLabelsV1 } from "../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import { productLabelCataloguesV1 } from "../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🏷️catalogues/🟦️.ts";
import { readJourneySuiteV1 } from "../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";
import corners from "../../../../../../../../../✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/🔬️unit/🔣️corner-radii.json";
import holes from "../../../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/⏱️operation-jobs/🧪️tests/🧫️fixtures/🕳️holes/🔣️.json";
import expected from "./🔣️.json";
import schema from "./🧬️schema/🔣️.json";
import { assertShownV1, shownNumberV1, solidVerifiersV1 } from "./🟦️.ts";

const workspace = findWorkspaceRoot(), suitePath = "✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧱️solids/🔣️.json";
const { suite, matrix } = readJourneySuiteV1(workspace, suitePath);
const documents: Readonly<Record<string, string>> = Object.fromEntries(matrix.rows.flatMap(row => row.steps.flatMap(step => step.do === "upload" ? [[row.id, step.content]] : [])));
const wasm = await loadManifold();
wasm.setup();
const { Manifold, CrossSection } = wasm;
type Point = [number, number, number];
const cube = (size: Point, offset: Point = [0, 0, 0]) => Manifold.cube(size).translate(offset);
const rounded = (size: Point, radius: number) => Manifold.hull([0, 1, 2, 3, 4, 5, 6, 7].map(corner => Manifold.sphere(radius, 256).translate(size.map((length, axis) => (corner >> axis & 1) === 1 ? length - radius : radius) as Point)));
const volume = (body: InstanceType<typeof Manifold>) => body.volume();
const close = (id: keyof typeof expected.readings, value: number, relative = 0.001) => expect(Math.abs(value - expected.readings[id].value) / Math.max(1, Math.abs(value)), `${id}: ${value}`).toBeLessThan(relative);

test("Ajv admits the expectations", () => {
  const validate = new Ajv2020({ strict: false }).compile(schema);
  expect(validate(expected), JSON.stringify(validate.errors)).toBe(true);
  expect(validate({ ...expected, readings: {} })).toBe(false);
});

test("manifold-3d gives the volumes and areas of the solid journeys", () => {
  const common = cube([4, 3, 2]).intersect(cube([3, 3, 3], [2, 1, 1]));
  const { min, max } = common.boundingBox(), size = [0, 1, 2].map(axis => max[axis]! - min[axis]!) as Point;
  expect([...min].map((value, axis) => value + [5, 0, 0][axis]!)).toEqual(expected.extents["chain-moved"].min);
  close("chain-rounded", volume(rounded(size, 0.25)));
  close("chain-rounder", volume(rounded(size, 0.3)));
  close("section-area", Manifold.cylinder(2, 1, 1, 1024).slice(1).area());
  const [plus, minus] = cube([4, 3, 2]).splitByPlane([1, 0, 0], 1);
  close("split-plus", volume(plus));
  close("split-minus", volume(minus));
  close("extrude-volume", volume(CrossSection.circle(1, 1024).scale([2, 1]).extrude(3)));
  close("sweep-volume", volume(CrossSection.circle(0.5, 512).translate([3, 0]).revolve(1024, 90)));
  const top = (radius: number, depth: number) => Manifold.cylinder(depth, radius, radius, 1024).translate([2, 1.5, 2 - depth]);
  const drilled = cube([4, 3, 2]).subtract(top(0.25, 2));
  close("hole-volume", volume(drilled));
  close("counterbore-volume", volume(drilled.subtract(top(0.5, 0.4))));
  const globe = Manifold.sphere(1, 512).translate([5, 1, 1]), composite = cube([2, 2, 2]).add(globe);
  close("step-before", volume(composite));
  close("step-after", volume(composite));
  expect([...composite.boundingBox().max].map(Math.round)).toEqual(expected.extents["step-composite"].max);
  for (const [count, id] of [[3, "pattern-three"], [4, "pattern-four"]] as const) close(id, volume(Manifold.union(Array.from({ length: count }, (_, index) => cube([2, 2, 2], [4 * index, 0, 0])))));
  close("long-single", volume(rounded([2, 2, 2], 0.25)));
  close("graph-volume", volume(cube([2, 2, 2])));
  close("catalogue-volume", volume(cube([1, 1, 1])));
});

test("three gives the curve lengths and the distance between the curved bodies", () => {
  const line = (from: number, to: number) => new LineCurve3(new Vector3(from, 0, 0), new Vector3(to, 0, 0)).getLength();
  close("trim-length", line(1, 3));
  close("extend-length", line(0, 5));
  close("join-length", line(0, 2) + line(2, 4));
  expect(expected.readings["split-count"].value).toBe(2);
  const ring = new TorusGeometry(3, 0.5, 256, 1024).getAttribute("position");
  for (const [shift, id] of [[0.5, "distance-near"], [1, "distance-nearer"]] as const) {
    let nearest = Infinity;
    for (let index = 0; index < ring.count; index++) nearest = Math.min(nearest, new Vector3().fromBufferAttribute(ring, index).distanceTo(new Vector3(shift, 0, 0)) - 1);
    close(id, nearest);
  }
});

test("the hole and corner numbers are those of the committed oracle fixtures", () => {
  for (const [name, id] of [["through", "hole-volume"], ["counterbore", "counterbore-volume"]] as const) close(id, holes.cases.find(row => row.name === name)!.volume, 1e-6);
  const three = corners.rows.find(row => row.id === "three-different")!;
  close("corner-volume", three.volume, three.tolerance);
  const slid = (id: string) => Number(new RegExp(`input-slider id="${id}" .* value=([0-9.]+) `, "u").exec(documents["corner-radii"]!)![1]);
  expect(["a", "b", "c"].map(slid)).toEqual(corners.box);
  expect(["rx", "ry", "rz"].map(slid)).toEqual(three.radii);
});

test("every uploaded document wires only its own widgets and holds the nodes read from it", () => {
  expect(Object.keys(documents)).toHaveLength(matrix.rows.length - 1);
  for (const reading of Object.values(expected.readings)) if (reading.row !== "catalogue-measure") expect(documents[reading.row], reading.row).toContain(`neuron id="${reading.node}"`);
  for (const [row, text] of Object.entries(documents)) {
    const ids = new Set([...text.matchAll(/(?:input-slider|neuron) id="([\w-]+)"/gu)].map(found => found[1]!));
    const ends = [...text.matchAll(/^ {2}e\d+ ([\w-]+)@[\w*]+->([\w-]+)@[\w*]+$/gmu)].flatMap(found => [found[1]!, found[2]!]);
    expect(ends.length, row).toBe(2 * [...text.matchAll(/^ {2}e\d+ /gmu)].length);
    expect(ends.filter(end => !ids.has(end)), row).toEqual([]);
  }
});

test("an output row passes only with the expected number", () => {
  expect(shownNumberV1("Volume: 18.849555921538759")).toBeCloseTo(6 * Math.PI, 10);
  expect(shownNumberV1("Volumen: veraltet")).toBeUndefined();
  expect(() => assertShownV1("Area: 3.14159265", Math.PI, 0.001)).not.toThrow();
  expect(() => assertShownV1("Volume: 8", 24, 0.001)).toThrow("expected");
  expect(() => assertShownV1(null, 24, 0.001)).toThrow("no number");
});

test("the matrix admits its labels, names only known verifiers and keeps the step budgets", () => {
  expect(Object.keys(admitMatrixLabelsV1(matrix, productLabelCataloguesV1(workspace, suite.catalogues))).length).toBeGreaterThan(0);
  expect(JSON.stringify(matrix.rows.map(row => row.steps))).not.toMatch(/"name":\{|"text":\{|"(?:selector|css|xpath|testId)"/u);
  for (const row of matrix.rows) {
    expect(row.steps.length, row.id).toBeLessThanOrEqual(32);
    expect(row.steps.length * row.budgetMs, row.id).toBeLessThanOrEqual(60000);
    expect(row.budgetMs, row.id).toBeGreaterThanOrEqual(5013);
    for (const step of row.steps) if (step.do === "verify") expect(Object.hasOwn(solidVerifiersV1, step.id), `${row.id} ${step.id}`).toBe(true);
  }
});

test("every journey file declares exactly its own journey", () => {
  for (const journey of suite.journeys) {
    const entry = readFileSync(join(workspace, journey.file), "utf8");
    expect([...entry.matchAll(/\bosDevJourneyTestsV1\s*\(/gu)]).toHaveLength(1);
    expect(entry).toContain(`osDevJourneyTestsV1("${suitePath}", "${journey.id}", test`);
  }
});
