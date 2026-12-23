import Ajv2020 from "ajv/dist/2020.js";
import { expect, test } from "bun:test";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { findWorkspaceRoot } from "@semio-tech/process/routing";
import { Box3, BoxGeometry, BufferAttribute, BufferGeometry, LineCurve3, SphereGeometry, TubeGeometry, Vector3 } from "three";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { Mesh } from "three";
import { admitMatrixLabelsV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import { resolveLabelV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🏷️labels/🟦️.ts";
import { productLabelCataloguesV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🏷️catalogues/🟦️.ts";
import { readJourneySuiteV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";
import expected from "./🔣️.json";
import schema from "./🧬️schema/🔣️.json";
import { assertEvaluatedExampleV1, assertExtentsV1, assertSolidsV1, exampleLabelsV1, sceneBoundsV1, workflowVerifiersV1, type WorkflowSceneV1, type WorkflowStatusV1 } from "./🟦️.ts";

const workspace = findWorkspaceRoot();
const examples = join(workspace, "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples");
const { suite, matrix } = readJourneySuiteV1(workspace, "✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🔣️.json");

test("Ajv admits the workflow expectations", () => {
  const validate = new Ajv2020({ strict: false }).compile(schema);
  expect(validate(expected), JSON.stringify(validate.errors)).toBe(true);
  expect(validate({ ...expected, examples: [] })).toBe(false);
});

test("the expectations hold every bundled example with its authored widgets and previews", () => {
  const found = readdirSync(examples, { withFileTypes: true }).filter(entry => entry.isDirectory()).flatMap(entry => {
    let names: string[];
    try { names = readdirSync(join(examples, entry.name, "🖼️assets"), { withFileTypes: true }).filter(asset => asset.isDirectory()).map(asset => asset.name); } catch { return []; }
    const source = readFileSync(join(examples, entry.name, "🖼️assets", names[0]!, "🗣️.dsl.semio"), "utf8");
    const id = /pub const ID: &str = "([^"]+)";/u.exec(readFileSync(join(examples, entry.name, "🦀️.rs"), "utf8"))![1]!;
    const widgets = [...source.matchAll(/^\s*(?:input-slider|neuron|output-preview) id="?([\w-]+)"?(.*)$/gmu)];
    return [{ id, widgets: widgets.map(row => row[1]!).sort(), previews: widgets.filter(row => row[2]!.includes("preview=true")).map(row => row[1]!).sort() }];
  });
  const sorted = expected.examples.map(row => ({ id: row.id, widgets: [...row.widgets].sort(), previews: [...row.previews].sort() }));
  expect(found.sort((a, b) => a.id.localeCompare(b.id))).toEqual(sorted.sort((a, b) => a.id.localeCompare(b.id)));
  expect([...exampleLabelsV1(workspace).keys()].sort()).toEqual(sorted.map(row => row.id).sort());
});

test("the matrix admits its labels and names only known verifiers", () => {
  expect(Object.keys(admitMatrixLabelsV1(matrix, productLabelCataloguesV1(workspace, suite.catalogues))).length).toBeGreaterThan(0);
  const known = new Set([...Object.keys(workflowVerifiersV1), "box-fillet-scene"]);
  for (const row of matrix.rows) for (const step of row.steps) if (step.do === "verify") expect(known.has(step.id), `${row.id} ${step.id}`).toBe(true);
});

test("the all-examples rows step through every example once", () => {
  const steps = matrix.rows.filter(row => row.id.startsWith("all-examples-")).flatMap(row => row.steps);
  expect(steps.map(step => step.do === "verify" ? step.id : "").sort()).toEqual(expected.examples.map(row => `example-${row.id}`).sort());
});

test("every workflow step that may wait for a solid outlasts the slowest measured evaluation of its document", () => {
  const added = ["build", "build-value", "generate", "transform-move", "transform-rotate", "transform-scale", "delete-undo-redo", "import", "export", "export-obj", "union-spheres", "spline-two-points", "step-two-solids", "sweep-in-plane"];
  for (const row of matrix.rows) {
    const floor = added.includes(row.id) ? 5013 : row.id.startsWith("all-examples-") ? 25300 : 0;
    expect(row.budgetMs, row.id).toBeGreaterThanOrEqual(floor);
  }
});

test("each export row scopes its one Execute button to the export form", () => {
  for (const id of ["export", "export-obj"]) {
    const step = matrix.rows.find(row => row.id === id)!.steps.at(-1)!;
    expect(step.do).toBe("download");
    if (step.do === "download") expect(step.target.within?.role).toBe("button");
  }
});

const delivered = (): { scene: WorkflowSceneV1; box: Box3 } => {
  const group = new OBJLoader().parse(expected.imported.lines.join("\n"));
  let positions: number[] = [];
  group.traverse(node => { if (node instanceof Mesh) positions = Array.from((node.geometry.getAttribute("position") as BufferAttribute).array); });
  return { box: new Box3().setFromObject(group), scene: { meshes: [{ id: "mesh", data: { positions } }], instances: [{ id: `${expected.imported.node}@meshOut#0`, meshId: "mesh" }] } };
};

test("the delivered OBJ has the expected extents as three measures them", () => {
  const { scene, box } = delivered();
  expect(box.getSize(new Vector3()).toArray().sort() as number[]).toEqual(expected.imported.extents);
  expect(sceneBoundsV1(scene)).toEqual({ min: box.min.toArray(), max: box.max.toArray() });
  expect(() => assertExtentsV1(scene, expected.imported.node, expected.imported.extents)).not.toThrow();
  expect(() => assertExtentsV1(scene, expected.imported.node, [1, 1, 1])).toThrow("extents");
  expect(() => assertExtentsV1(scene, "absent", expected.imported.extents)).toThrow("no visible geometry");
});

test("an example passes only with its own widgets, all evaluated, and previewed geometry", () => {
  const example = expected.examples.find(row => row.id === "box-fillet-preview")!;
  const status: WorkflowStatusV1 = Object.fromEntries(example.widgets.map(widget => [widget, { status: "ok" }]));
  const { scene } = delivered();
  const shown = { ...scene, instances: [{ id: "fillet@solid#0", meshId: "mesh" }] };
  expect(() => assertEvaluatedExampleV1(example.id, status, shown)).not.toThrow();
  expect(() => assertEvaluatedExampleV1(example.id, { ...status, fillet: { status: "error" } }, shown)).toThrow("not evaluated");
  expect(() => assertEvaluatedExampleV1(example.id, { ...status, extra: { status: "ok" } }, shown)).toThrow("shows the widgets");
  expect(() => assertEvaluatedExampleV1(example.id, status, { meshes: [], instances: [] })).toThrow("shows no geometry");
});

const sorted = (box: Box3): number[] => box.getSize(new Vector3()).toArray().sort((a, b) => a - b);
const slid = (lines: readonly string[], id: string): number => Number(new RegExp(`input-slider id="${id}" .* value=([0-9.]+) `, "u").exec(lines.join("\n"))![1]);

test("every opened document wires only its own widgets", () => {
  for (const document of Object.values(expected.documents)) {
    const text = document.lines.join("\n"), ids = new Set([...text.matchAll(/(?:input-slider|neuron) id="([\w-]+)"/gu)].map(row => row[1]!));
    const ends = [...text.matchAll(/^ {2}e\d+ ([\w-]+)@\w+->([\w-]+)@\w+$/gmu)].flatMap(row => [row[1]!, row[2]!]);
    expect(ends.length).toBeGreaterThan(0);
    expect(ends.filter(end => !ids.has(end))).toEqual([]);
    expect(ids.has(document.node)).toBe(true);
  }
});

test("three measures the union of the two spheres the document places", () => {
  const { union } = expected.documents, radius = slid(union.lines, "radius");
  const box = new Box3();
  for (const x of [0, slid(union.lines, "apart")]) box.union(new Box3().setFromBufferAttribute(new SphereGeometry(radius, 64, 32).translate(x, 0, 0).getAttribute("position") as BufferAttribute));
  sorted(box).forEach((value, axis) => expect(Math.abs(value - [...union.extents].sort((a, b) => a - b)[axis]!)).toBeLessThan(union.tolerance));
});

test("three measures the line a spline through two points is", () => {
  const { spline } = expected.documents;
  const curve = new BufferGeometry().setFromPoints(new LineCurve3(new Vector3(), new Vector3(Number(spline.x), 0, 0)).getPoints(8));
  expect(sorted(new Box3().setFromBufferAttribute(curve.getAttribute("position") as BufferAttribute))).toEqual([...spline.extents].sort((a, b) => a - b));
});

test("three measures the tube a circle sweeps along a path lying in its own plane", () => {
  const { sweep } = expected.documents;
  const tube = new TubeGeometry(new LineCurve3(new Vector3(), new Vector3(Number(sweep.x), 0, 0)), 8, sweep.radius, 64);
  sorted(new Box3().setFromBufferAttribute(tube.getAttribute("position") as BufferAttribute)).forEach((value, axis) => expect(Math.abs(value - [...sweep.extents].sort((a, b) => a - b)[axis]!)).toBeLessThan(sweep.tolerance));
});

test("three measures the two solids of the STEP file the journey pastes", () => {
  const { step } = expected.documents;
  const source = readFileSync(join(workspace, step.source), "utf8");
  const rows = new Map([...source.matchAll(/^#(\d+)\s*=\s*([^;]*);/gmu)].map(row => [row[1]!, row[2]!]));
  const references = (id: string): string[] => [...rows.get(id)!.matchAll(/#(\d+)/gu)].map(row => row[1]!);
  const solids = [...rows].filter(([, row]) => row.startsWith("MANIFOLD_SOLID_BREP")).map(([id]) => {
    const seen = new Set<string>(), queue = [id], box = new Box3();
    while (queue.length > 0) {
      const next = queue.pop()!;
      if (seen.has(next)) continue;
      seen.add(next);
      queue.push(...references(next));
      if (rows.get(next)!.startsWith("VERTEX_POINT")) box.expandByPoint(new Vector3().fromArray(/\(([^()]*)\)\s*\)$/u.exec(rows.get(references(next)[0]!)!)![1]!.split(",").map(Number)));
    }
    return { min: box.min.toArray(), max: box.max.toArray() };
  });
  expect<unknown>(solids).toEqual(step.solids);
});

test("two solids are told apart from one box of the same extents", () => {
  const { step } = expected.documents;
  const scene = (boxes: readonly { min: readonly number[]; max: readonly number[] }[]): WorkflowSceneV1 => ({
    meshes: boxes.map((box, index) => {
      const size = box.max.map((value, axis) => value - box.min[axis]!), geometry = new BoxGeometry(size[0], size[1], size[2]).translate(...(size.map((value, axis) => box.min[axis]! + value / 2) as [number, number, number]));
      return { id: `${index}`, data: { positions: Array.from((geometry.getAttribute("position") as BufferAttribute).array) } };
    }),
    instances: boxes.map((_, index) => ({ id: `${step.node}@geometry#${index}`, meshId: `${index}` })),
  });
  expect(() => assertSolidsV1(scene(step.solids), step.node, step.solids)).not.toThrow();
  expect(() => assertSolidsV1(scene([{ min: [0, 0, 0], max: [20, 20, 20] }]), step.node, step.solids)).toThrow("outside its solids");
  expect(() => assertSolidsV1(scene(step.solids.slice(0, 1)), step.node, step.solids)).toThrow("lacks the corner");
});

const targets = matrix.rows.flatMap(row => row.steps).flatMap(step => (step.do === "verify" ? [] : [step.target]));

test("tree rows picked by identity are found by their row key, never by a name", () => {
  const rows = targets.map(target => target.within ?? target).filter(target => target.role === "treeitem" && target.rowKey !== undefined);
  expect(rows.length).toBeGreaterThan(0);
  for (const row of rows) expect(row.rowKey).toMatch(/^(?:n:[a-z][A-Za-z0-9_-]*|procedural-play-catalogue\.(?:neuron\.[a-z0-9.]+[A-Za-z0-9]|[a-z]+\/[A-Za-z0-9 /]+[A-Za-z0-9]))$/u);
  const named = targets.filter(target => target.role === "treeitem" && /catalogue_|Brep|Fillet|Inset|Size|Import|Interpolat/u.test(`${target.name ?? ""} ${target.pattern ?? ""}`));
  expect(named).toEqual([]);
});

test("every catalogue row a journey picks is found by its operator id and checked by its own name in English and German", () => {
  const catalogues = productLabelCataloguesV1(workspace, suite.catalogues);
  const picks = targets.filter(target => target.within?.rowKey?.startsWith("procedural-play-catalogue.neuron."));
  expect(picks.length).toBeGreaterThan(0);
  for (const pick of picks) {
    const operator = pick.within!.rowKey!.slice("procedural-play-catalogue.neuron.".length);
    expect(pick.role).toBe("button");
    expect(pick.name).toBe(`g3d-terms:catalogue_${operator.replaceAll(".", "_")}`);
    const [en, de] = (["en", "de"] as const).map(language => resolveLabelV1(catalogues, pick.name!, language));
    expect(en).not.toBe(de);
  }
});

test("every journey whose row names a verifier registers the workflow verifiers", () => {
  for (const journey of suite.journeys) {
    const row = matrix.rows.find(candidate => candidate.id === journey.id);
    if (!row?.steps.some(step => step.do === "verify" && Object.hasOwn(workflowVerifiersV1, step.id))) continue;
    expect(readFileSync(join(workspace, journey.file), "utf8"), journey.id).toContain("workflowVerifiersV1");
  }
});
