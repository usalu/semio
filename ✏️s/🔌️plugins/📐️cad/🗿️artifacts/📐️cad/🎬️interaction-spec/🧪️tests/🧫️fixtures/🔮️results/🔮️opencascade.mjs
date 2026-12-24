/** 🔮️ OpenCASCADE as the third-party oracle of `🔣️.json`: `node 🔮️opencascade.mjs` from the repository root. */
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";

const require = createRequire(join(process.cwd(), "✏️s/package.json"));
const entry = require.resolve("brepjs-opencascade");
const oc = await (await import(entry)).default({ wasmBinary: readFileSync(join(dirname(entry), "brepjs_single.wasm")), locateFile: (file) => join(dirname(entry), file) });
const { scene, cases } = JSON.parse(readFileSync(join(import.meta.dirname, "🔣️.json"), "utf8"));

const make = (name, ...args) => {
  const known = [...Array.from({ length: 30 }, (_, index) => `${name}_${index + 1}`), name].filter((key) => oc[key]);
  for (const key of known) {
    try {
      return new oc[key](...args);
    } catch {}
  }
  throw new Error(`${name} takes no ${args.length} such arguments`);
};
const point = (at) => make("gp_Pnt", ...at);
const progress = () => make("Message_ProgressRange");
const explore = (shape, kind) => {
  const found = [];
  for (const walk = make("TopExp_Explorer", shape, oc.TopAbs_ShapeEnum[`TopAbs_${kind}`], oc.TopAbs_ShapeEnum.TopAbs_SHAPE); walk.More(); walk.Next()) found.push(walk.Current());
  return found;
};
const gap = (from, to) => {
  const reach = make("BRepExtrema_DistShapeShape");
  reach.LoadS1(from);
  reach.LoadS2(to);
  reach.Perform(progress());
  return reach.Value();
};
const shapeOf = (name) => {
  const { kind, origin, extent } = scene[name];
  if (kind === "box") return make("BRepPrimAPI_MakeBox", point(origin), ...extent).Shape();
  const radius = extent[0] / 2;
  const axis = make("gp_Ax2_4", point([origin[0] + radius, origin[1] + radius, origin[2]]), make("gp_Dir_5", 0, 0, 1));
  return make("BRepPrimAPI_MakeCylinder_3", axis, radius, extent[2]).Shape();
};
const measured = (shapes) => {
  let volume = 0;
  let solids = 0;
  for (const shape of shapes) {
    const properties = make("GProp_GProps");
    oc.BRepGProp.VolumeProperties_2(shape, properties, 1e-10, false, false);
    volume += properties.Mass();
    solids += explore(shape, "SOLID").length;
  }
  return { volume, solids };
};
const combined = (kind, a, b) => make(`BRepAlgoAPI_${kind}`, a, b, progress()).Shape();
const united = (names) => names.map(shapeOf).reduce((sum, next) => combined("Fuse", sum, next));

const plane = (name) => {
  const cutter = scene[name];
  if (cutter.kind === "plane") return { at: cutter.point, normal: cutter.normal };
  const [[x, y], [u, v]] = cutter.points;
  return { at: [x, y, 0], normal: [v - y, x - u, 0] };
};
const side = (at, { at: on, normal }) => Math.sign(normal.reduce((sum, part, axis) => sum + part * (at[axis] - on[axis]), 0));
const half = ({ at, normal }, sign) => {
  const unit = normal.map((part) => (sign * part) / Math.hypot(...normal));
  const face = make("BRepBuilderAPI_MakeFace_9", make("gp_Pln_3", point(at), make("gp_Dir_5", ...unit)), -100, 100, -100, 100).Face();
  return make("BRepPrimAPI_MakePrism", face, make("gp_Vec", ...unit.map((part) => part * 100)), false, true).Shape();
};
const cut = (name, cutters, trim) =>
  cutters.map(plane).reduce(
    (pieces, cutter) =>
      pieces.flatMap((piece) =>
        [1, -1]
          .filter((sign) => !trim || sign !== side(scene[name].origin, cutter))
          .map((sign) => combined("Common", piece, half(cutter, sign)))
          .filter((part) => explore(part, "SOLID").length > 0),
      ),
    [shapeOf(name)],
  );
const curves = (name, cutters, trim) => {
  const points = scene[name].points;
  const crossings = cutters.map(plane).reduce((count, cutter) => count + points.slice(1).filter((end, index) => side(points[index], cutter) * side(end, cutter) < 0).length, 0);
  return trim ? crossings : crossings + 1;
};

const picked = (shape, at) => {
  const vertex = make("BRepBuilderAPI_MakeVertex", point(at)).Vertex();
  const near = explore(shape, "EDGE").map((edge) => ({ edge, apart: gap(vertex, edge) }));
  return oc.TopoDS_Cast.Edge(near.reduce((best, next) => (next.apart < best.apart ? next : best)).edge);
};
const blended = ({ action, params }) => {
  const shape = shapeOf(params.edges[0].object);
  const fillet = action === "edit.fillet";
  const maker = fillet ? make("BRepFilletAPI_MakeFillet", shape, oc.ChFi3d_FilletShape.ChFi3d_Rational) : make("BRepFilletAPI_MakeChamfer", shape);
  params.edges.forEach(({ at }) => maker.Add_2(fillet ? params.radius : params.distance, picked(shape, at)));
  maker.Build(progress());
  if (!maker.IsDone()) throw new Error("no result");
  return maker.Shape();
};

const BOOLEANS = {
  "solid.union": ({ targets }) => [united(targets)],
  "solid.intersection": ({ first, second }) => [combined("Common", united(first), united(second))],
  "solid.difference": ({ base, cutters }) => [combined("Cut", united(base), united(cutters))],
};
const built = (row) => {
  if (BOOLEANS[row.action]) return { shapes: BOOLEANS[row.action](row.params), curves: 0 };
  if (row.action === "edit.fillet" || row.action === "edit.chamfer") return { shapes: [blended(row)], curves: 0 };
  const trim = row.action === "edit.trim";
  const solid = row.params.targets.filter((name) => scene[name].kind !== "wire");
  const wires = row.params.targets.filter((name) => scene[name].kind === "wire");
  return { shapes: solid.flatMap((name) => cut(name, row.params.cutters, trim)), curves: wires.reduce((sum, name) => sum + curves(name, row.params.cutters, trim), 0) };
};

let agreed = 0;
let checked = 0;
for (const row of cases) {
  if (row.expect.volume === undefined) continue;
  checked += 1;
  try {
    const { shapes, curves: pieces } = built(row);
    const found = measured(shapes);
    const solids = row.expect.parts - pieces;
    if (Math.abs(found.volume - row.expect.volume) <= 1e-6 * row.expect.volume && found.solids === solids) agreed += 1;
    else console.log(`${row.name}: volume ${found.volume}, ${found.solids} solids; table ${row.expect.volume}, ${solids}`);
  } catch (error) {
    console.log(`${row.name}: ${error.message ?? error}`);
  }
}
console.log(`${agreed} of ${checked} solid results reproduced by OpenCASCADE (volume and solid count)`);
process.exitCode = agreed === checked ? 0 : 1;
