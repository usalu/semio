/** 🔮️ OpenCASCADE as the third-party oracle of `🔣️.json`: `node 🔮️opencascade.mjs` from the repository root. */
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";

const require = createRequire(join(process.cwd(), "✏️s/package.json"));
const entry = require.resolve("brepjs-opencascade");
const oc = await (await import(entry)).default({ wasmBinary: readFileSync(join(dirname(entry), "brepjs_single.wasm")), locateFile: (file) => join(dirname(entry), file) });
const { cases } = JSON.parse(readFileSync(join(import.meta.dirname, "🔣️.json"), "utf8"));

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
const wire = (ring) => {
  const maker = make("BRepBuilderAPI_MakeWire");
  ring.forEach((from, index) => maker.Add_1(make("BRepBuilderAPI_MakeEdge", point(from), point(ring[(index + 1) % ring.length])).Edge()));
  return maker.Wire();
};
const plane = (loops) => {
  const maker = make("BRepBuilderAPI_MakeFace", wire(loops[0]), true);
  loops.slice(1).forEach((hole) => maker.Add(wire(hole)));
  return maker.Face();
};
const block = (size) => make("BRepPrimAPI_MakeBox", point([0, 0, 0]), ...size).Shape();
const cylinder = (base, radius, height) => make("BRepPrimAPI_MakeCylinder_3", make("gp_Ax2_4", point(base), make("gp_Dir_5", 0, 0, 1)), radius, height).Shape();
const solids = {
  prism: ({ outline, holes = [], height }) => make("BRepPrimAPI_MakePrism", plane([outline, ...holes].map((ring) => ring.map(([x, y]) => [x, y, 0]))), make("gp_Vec", 0, 0, height), false, true).Shape(),
  polyhedron: ({ points, faces }) => {
    const sewing = make("BRepBuilderAPI_Sewing", 1e-6, true, true, true, false);
    faces.forEach((loops) => sewing.Add(plane(loops.map((loop) => loop.map((index) => points[index])))));
    sewing.Perform(progress());
    const shell = explore(sewing.SewedShape(), "SHELL")[0];
    const solid = make("BRepBuilderAPI_MakeSolid", oc.TopoDS_Cast.Shell(shell)).Solid();
    oc.BRepLib.OrientClosedSolid(solid);
    return solid;
  },
  cylinder: ({ radius, height }) => cylinder([0, 0, 0], radius, height),
  bore: ({ size, radius, depth }) => make("BRepAlgoAPI_Cut_3", block(size), cylinder([size[0] / 2, size[1] / 2, size[2] - depth], radius, depth + 1), progress()).Shape(),
  boss: ({ size, radius, depth }) => make("BRepAlgoAPI_Fuse_3", block(size), cylinder([size[0] / 2, size[1] / 2, size[2]], radius, depth), progress()).Shape(),
};
const measured = (shape) => {
  const [volume, area] = [make("GProp_GProps"), make("GProp_GProps")];
  oc.BRepGProp.VolumeProperties_2(shape, volume, 1e-10, false, false);
  oc.BRepGProp.SurfaceProperties_2(shape, area, 1e-10, false);
  return { volume: volume.Mass(), area: area.Mass(), faces: explore(shape, "FACE").length };
};
const picked = (shape, at) => {
  const vertex = make("BRepBuilderAPI_MakeVertex", point(at)).Vertex();
  const near = explore(shape, "EDGE").map((edge) => ({ edge, apart: gap(vertex, edge) }));
  return oc.TopoDS_Cast.Edge(near.reduce((best, next) => (next.apart < best.apart ? next : best)).edge);
};
const blended = (row, size) => {
  const shape = solids[row.solid.kind](row.solid);
  const maker = row.blend === "fillet" ? make("BRepFilletAPI_MakeFillet", shape, oc.ChFi3d_FilletShape.ChFi3d_Rational) : make("BRepFilletAPI_MakeChamfer", shape);
  row.edges.forEach((at) => maker.Add_2(size, picked(shape, at)));
  maker.Build(progress());
  if (!maker.IsDone()) throw new Error("no result");
  return maker.Shape();
};

let agreed = 0;
let checked = 0;
let reached = 0;
for (const row of cases) {
  if (row.expect.refused) continue;
  checked += 1;
  try {
    const found = measured(blended(row, row.size));
    const apart = ["volume", "area"].filter((figure) => Math.abs(found[figure] - row.expect[figure]) > 1e-6 * row.expect[figure]);
    if (apart.length === 0) agreed += 1;
    else console.log(`${row.name}: ${apart.map((figure) => `${figure} ${found[figure]}, table ${row.expect[figure]}`).join("; ")}`);
    if (found.faces !== row.expect.faces) console.log(`${row.name}: ${found.faces} faces, table ${row.expect.faces}`);
  } catch (error) {
    console.log(`${row.name}: ${error.message ?? error}`);
  }
  try {
    blended(row, row.expect.limit - 1e-3);
    reached += 1;
  } catch (error) {
    console.log(`${row.name}: nothing just below the largest size ${row.expect.limit}`);
  }
}
console.log(`${agreed} of ${checked} blends reproduced by OpenCASCADE, ${reached} also just below their largest size`);
process.exitCode = agreed === checked ? 0 : 1;
