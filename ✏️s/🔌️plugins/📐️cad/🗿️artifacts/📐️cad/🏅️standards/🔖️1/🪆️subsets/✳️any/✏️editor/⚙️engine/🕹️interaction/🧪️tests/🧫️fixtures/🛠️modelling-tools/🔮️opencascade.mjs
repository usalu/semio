/** 🔮️ OpenCASCADE as the third-party oracle of `🔣️.json`: every case's body built by OpenCASCADE's own operations and
 * measured, `node 🔮️opencascade.mjs` from the repository root. */
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";

const require = createRequire(join(process.cwd(), "✏️s/package.json"));
const entry = require.resolve("brepjs-opencascade");
const oc = await (await import(entry)).default({ wasmBinary: readFileSync(join(dirname(entry), "brepjs_single.wasm")), locateFile: (file) => join(dirname(entry), file) });
const { cases, exact } = JSON.parse(readFileSync(join(import.meta.dirname, "🔣️.json"), "utf8"));

const make = (name, ...args) => {
  const known = [...Array.from({ length: 30 }, (_, index) => `${name}_${index + 1}`), name].filter((key) => oc[key]);
  let failure;
  for (const key of known) {
    try {
      return new oc[key](...args);
    } catch (error) {
      failure = error;
    }
  }
  throw new Error(`${name} takes no ${args.length} such arguments: ${failure}`);
};
const call = (object, name, ...args) => {
  for (const key of [name, ...Array.from({ length: 12 }, (_, index) => `${name}_${index + 1}`)]) {
    if (!object[key]) continue;
    try {
      return object[key](...args);
    } catch {}
  }
  throw new Error(`${name} takes no ${args.length} such arguments`);
};
const PI = Math.PI;
const point = (at) => make("gp_Pnt", ...at);
const direction = (at) => make("gp_Dir", ...at);
const vector = (at) => make("gp_Vec", ...at);
const axis = (origin, along = [0, 0, 1]) => make("gp_Ax1", point(origin), direction(along));
const frame = (origin) => make("gp_Ax2", point(origin), direction([0, 0, 1]));
const progress = () => make("Message_ProgressRange");
const explore = (shape, kind) => {
  const found = [];
  for (const walk = make("TopExp_Explorer", shape, oc.TopAbs_ShapeEnum[`TopAbs_${kind}`], oc.TopAbs_ShapeEnum.TopAbs_SHAPE); walk.More(); walk.Next()) found.push(walk.Current());
  return found;
};
const measure = (shape, kind) => {
  if (kind === "curve") {
    const adaptor = new oc.BRepAdaptor_Curve_2(oc.TopoDS_Cast.Edge(shape));
    const walk = new oc.GCPnts_TangentialDeflection_2(adaptor, 1e-4, 1e-6, 2, 1e-9, 1e-9);
    const points = Array.from({ length: walk.NbPoints() }, (_, index) => walk.Value(index + 1));
    return points.slice(1).reduce((sum, to, index) => sum + points[index].Distance(to), 0);
  }
  const properties = make("GProp_GProps");
  if (kind === "volume") call(oc.BRepGProp, "VolumeProperties", shape, properties, false, false, false);
  if (kind === "area") call(oc.BRepGProp, "SurfaceProperties", shape, properties, false, false);
  if (kind === "length") call(oc.BRepGProp, "LinearProperties", shape, properties, false, false);
  return Math.abs(properties.Mass());
};
const edge = (from, to) => make("BRepBuilderAPI_MakeEdge", point(from), point(to)).Edge();
const wireOf = (edges) => {
  const maker = make("BRepBuilderAPI_MakeWire");
  edges.forEach((item) => call(maker, "Add", item));
  return maker.Wire();
};
const polyline = (points, closed = true) => wireOf(points.slice(closed ? 0 : 1).map((to, index) => edge(closed ? to : points[index], closed ? points[(index + 1) % points.length] : to)));
const faceOf = (wire) => make("BRepBuilderAPI_MakeFace", wire, true).Face();
const rectangle = (x0, y0, x1, y1, z = 0) => polyline([[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]]);
const block = (origin, size) => make("BRepPrimAPI_MakeBox", point(origin), ...size).Shape();
const cylinder = (origin, radius, height) => new oc.BRepPrimAPI_MakeCylinder_3(frame(origin), radius, height).Shape();
const cut = (a, b) => make("BRepAlgoAPI_Cut", a, b, progress()).Shape();
const common = (a, b) => make("BRepAlgoAPI_Common", a, b, progress()).Shape();
const prism = (shape, along) => make("BRepPrimAPI_MakePrism", shape, vector(along), false, true).Shape();
const revolve = (shape, angle) => make("BRepPrimAPI_MakeRevol", shape, axis([0, 0, 0]), angle, false).Shape();
const list = (shapes) => {
  const found = make("TopTools_ListOfShape");
  shapes.forEach((shape) => call(found, "Append", shape));
  return found;
};

const box = () => block([0, 0, 0], [4, 3, 2]);
const normalOf = (face) => {
  const properties = make("GProp_GProps");
  call(oc.BRepGProp, "SurfaceProperties", face, properties, false, false);
  const c = properties.CentreOfMass();
  const at = [c.X() - 2, c.Y() - 1.5, c.Z() - 1];
  return [at[0] / 2, at[1] / 1.5, at[2]].map(Math.round);
};
const facesOf = (shape, wanted) => explore(shape, "FACE").map((face) => oc.TopoDS_Cast.Face(face)).filter((face) => wanted.some((normal) => `${normalOf(face)}` === `${normal}`));

const hollow = (open) => {
  if (!open.length) return cut(box(), block([0.2, 0.2, 0.2], [3.6, 2.6, 1.6]));
  const shape = box();
  const maker = make("BRepOffsetAPI_MakeThickSolid");
  maker.MakeThickSolidByJoin(shape, list(facesOf(shape, open)), -0.2, 1e-6, oc.BRepOffset_Mode.BRepOffset_Skin, false, false, oc.GeomAbs_JoinType.GeomAbs_Intersection, false, progress());
  return maker.Shape();
};
const grown = (distance) => {
  const maker = make("BRepOffsetAPI_MakeOffsetShape");
  maker.PerformByJoin(box(), distance, 1e-6, oc.BRepOffset_Mode.BRepOffset_Skin, false, false, oc.GeomAbs_JoinType.GeomAbs_Intersection, false, progress());
  return maker.Shape();
};
const drafted = (degrees) => {
  const shape = box();
  const maker = make("BRepOffsetAPI_DraftAngle", shape);
  for (const face of facesOf(shape, [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0]])) maker.Add(face, direction([0, 0, 1]), (degrees * PI) / 180, make("gp_Pln", point([0, 0, 0]), direction([0, 0, 1])), true);
  maker.Build(progress());
  return maker.Shape();
};
const offset = (wire, distance, round, open = false) => {
  const maker = make("BRepOffsetAPI_MakeOffset", wire, round ? oc.GeomAbs_JoinType.GeomAbs_Arc : oc.GeomAbs_JoinType.GeomAbs_Intersection, open);
  maker.Perform(distance, 0);
  return maker.Shape();
};
const ellipseEdge = () => make("BRepBuilderAPI_MakeEdge", make("gp_Elips", make("gp_Ax2", point([10, 10, 0]), direction([0, 0, 1]), direction([1, 0, 0])), 3, 1)).Edge();
const helixEdge = () => {
  const surface = new oc.Geom_CylindricalSurface_1(make("gp_Ax3", point([10, 10, 0]), direction([0, 0, 1]), direction([1, 0, 0])), 1);
  const line = new oc.Geom2d_Line_3(make("gp_Pnt2d", 0, 0), make("gp_Dir2d", 2 * PI, 2));
  const built = new oc.BRepBuilderAPI_MakeEdge_31(new oc.Handle_Geom2d_Curve_2(line), new oc.Handle_Geom_Surface_2(surface), 0, 3 * Math.hypot(2 * PI, 2)).Edge();
  call(oc.BRepLib, "BuildCurves3d", built);
  return built;
};
const bezierEdge = () => {
  const poles = new oc.TColgp_Array1OfPnt_2(1, 4);
  [[0, 0, 0], [1, 2, 0], [3, 2, 0], [4, 0, 0]].forEach((at, index) => call(poles, "SetValue", index + 1, point(at)));
  return make("BRepBuilderAPI_MakeEdge", new oc.Handle_Geom_Curve_2(new oc.Geom_BezierCurve_1(poles))).Edge();
};
const arcSlot = () => {
  const arc = (centre, from, to) => make("BRepBuilderAPI_MakeEdge", make("gp_Circ", frame(centre), 1), from, to).Edge();
  return wireOf([edge([10, 9, 0], [14, 9, 0]), arc([14, 10, 0], -PI / 2, PI / 2), edge([14, 11, 0], [10, 11, 0]), arc([10, 10, 0], PI / 2, (3 * PI) / 2)]);
};
const square = () => rectangle(0, 0, 4, 4);
const plane = () => faceOf(rectangle(0, 0, 4, 4, 1));
const window = () => prism(faceOf(rectangle(1, 1, 3, 3, -5)), [0, 0, 10]);

// OpenCASCADE mitres nothing there, so its rounded offset is measured and its four round corners replaced by sharp ones.
const turnedNotch = (reach) => {
  const arc = make("GC_MakeArcOfCircle", point([3, 2, 0]), point([2, 1.5, 0]), point([1, 2, 0])).Value();
  const notch = make("BRepBuilderAPI_MakeEdge", new oc.Handle_Geom_Curve_2(arc.get())).Edge();
  const wire = wireOf([edge([0, 0, 0], [4, 0, 0]), edge([4, 0, 0], [4, 2, 0]), edge([4, 2, 0], [3, 2, 0]), notch, edge([1, 2, 0], [0, 2, 0]), edge([0, 2, 0], [0, 0, 0])]);
  return ["length", offset(wire, reach, true), (8 - 2 * PI) * reach];
};

const bodies = {
  "shell with the top open": () => ["volume", hollow([[0, 0, 1]])],
  "closed shell": () => ["volume", hollow([])],
  "solid grown": () => ["volume", grown(0.5)],
  "solid shrunk": () => ["volume", grown(-0.5)],
  "draft of four sides": () => ["volume", drafted(10)],
  "revolve a face": () => ["volume", revolve(faceOf(polyline([[1, 0, 0], [2, 0, 0], [2, 0, 1], [1, 0, 1]])), 2 * PI)],
  "revolve a face a quarter": () => ["volume", revolve(faceOf(polyline([[1, 0, 0], [2, 0, 0], [2, 0, 1], [1, 0, 1]])), PI / 2)],
  "revolve a line into a cylinder": () => ["area", revolve(edge([1, 0, 0], [1, 0, 2]), 2 * PI)],
  "revolve a slant into a cone": () => ["area", revolve(edge([1, 0, 0], [2, 0, 1]), 2 * PI)],
  "revolve a wide arc into a dome": () => ["area", revolve(make("BRepBuilderAPI_MakeEdge", make("gp_Circ", make("gp_Ax2", point([0, 0, 0]), make("gp_Dir", 0, -1, 0), make("gp_Dir", 0, 0, -1)), 20), 0, PI).Edge(), 2 * PI)],
  "pipe along a line": () => ["volume", make("BRepOffsetAPI_MakePipe", polyline([[0, 0, 0], [0, 0, 5]], false), faceOf(wireOf([make("BRepBuilderAPI_MakeEdge", make("gp_Circ", frame([0, 0, 0]), 0.5)).Edge()]))).Shape()],
  cone: () => ["volume", new oc.BRepPrimAPI_MakeCone_3(frame([10, 0, 0]), 1, 0, 3).Shape()],
  "truncated cone": () => ["volume", new oc.BRepPrimAPI_MakeCone_3(frame([10, 0, 0]), 2, 1, 3).Shape()],
  torus: () => ["volume", new oc.BRepPrimAPI_MakeTorus_5(frame([10, 10, 0]), 3, 1).Shape()],
  "square pyramid": () => {
    const maker = make("BRepOffsetAPI_ThruSections", true, true, 1e-6);
    maker.AddWire(polyline([[12, 0, 0], [10, 2, 0], [8, 0, 0], [10, -2, 0]]));
    maker.AddVertex(make("BRepBuilderAPI_MakeVertex", point([10, 0, 3])).Vertex());
    maker.Build(progress());
    return ["volume", maker.Shape()];
  },
  "hexagonal prism": () => ["volume", prism(faceOf(polyline(Array.from({ length: 6 }, (_, i) => [10 + Math.cos((i * PI) / 3), Math.sin((i * PI) / 3), 0]))), [0, 0, 2])],
  tube: () => ["volume", cut(cylinder([10, 0, 0], 2, 3), cylinder([10, 0, -1], 1, 5))],
  rectangle: () => ["length", rectangle(10, 10, 14, 13)],
  "rectangle from its centre": () => ["length", rectangle(8, 9, 12, 11)],
  "rectangle by three points": () => ["length", polyline([[10, 10, 0], [13, 14, 0], [9, 17, 0], [6, 13, 0]])],
  hexagon: () => ["length", polyline(Array.from({ length: 6 }, (_, i) => [10 + 2 * Math.cos((i * PI) / 3), 10 + 2 * Math.sin((i * PI) / 3), 0]))],
  ellipse: () => ["curve", ellipseEdge()],
  slot: () => ["length", arcSlot()],
  helix: () => ["length", helixEdge()],
  "offset inward": () => ["length", offset(square(), -0.5, false)],
  "offset outward sharp": () => ["length", offset(square(), 0.5, false)],
  "offset outward round": () => ["length", offset(square(), 0.5, true)],
  "offset falls apart into two": () => ["length", offset(polyline([[0, 0, 0], [6, 0, 0], [6, 4, 0], [3.5, 4, 0], [3.5, 1, 0], [2.5, 1, 0], [2.5, 4, 0], [0, 4, 0]]), -0.75, false)],
  "offset of a spline": () => ["length", offset(wireOf([bezierEdge()]), -0.5, false, true)],
  "offset past a collapsing arc": () => turnedNotch(1.25),
  "offset beyond the mitre of an arc": () => turnedNotch(1.1),
  "surface with a hole": () => ["area", cut(faceOf(square()), window())],
  "trim by a line": () => ["area", common(plane(), block([2, -1, 0], [10, 10, 10]))],
  "trim a hole out": () => ["area", cut(plane(), window())],
  "trim to the inside": () => ["area", common(plane(), window())],
};

let failed = 0;
let compared = 0;
const skipped = [];
for (const { name, expect } of cases) {
  if (!bodies[name]) {
    skipped.push(name);
    continue;
  }
  try {
    const [kind, shape, correction = 0] = bodies[name]();
    const actual = measure(shape, kind) + correction;
    const wanted = expect[kind === "curve" ? "length" : kind];
    compared += 1;
    if (Math.abs(actual - wanted) > (expect.tolerance ?? 1e-6) * Math.max(1, wanted)) {
      failed += 1;
      console.log(`${name}: ${kind} ${actual}, expected ${wanted}`);
    }
  } catch (error) {
    failed += 1;
    console.log(`${name}: ${error.message ?? error}`);
  }
}
const ring = (center, major, minor) => new oc.BRepPrimAPI_MakeTorus_5(frame(center), major, minor).Shape();
const sphere = (center, radius) => new oc.BRepPrimAPI_MakeSphere_5(point(center), radius).Shape();
const grownShape = (shape, distance) => {
  const maker = make("BRepOffsetAPI_MakeOffsetShape");
  maker.PerformByJoin(shape, distance, 1e-7, oc.BRepOffset_Mode.BRepOffset_Skin, false, false, oc.GeomAbs_JoinType.GeomAbs_Intersection, false, progress());
  return maker.Shape();
};
const rounds = {
  "a cylinder stands on its origin": () => cylinder([10, 10, 0], 2, 3),
  "a sphere lies about its origin": () => sphere([-10, 0, 2], 1.5),
  "a grown cylinder": () => grownShape(cylinder([10, 10, 0], 2, 3), 0.5),
  "a shrunk sphere": () => grownShape(sphere([-10, 0, 2], 1.5), -0.5),
  "a ring of a few millimetres": () => ring([0, 0, 0], 0.004, 0.001),
  "a ring of hundreds of metres": () => ring([300, 200, 5], 150, 2),
};
for (const { name, bounds } of exact.cases) {
  compared += 1;
  try {
    const box = make("Bnd_Box");
    call(oc.BRepBndLib, "AddOptimal", rounds[name](), box, false, false);
    const found = [box.CornerMin(), box.CornerMax()].map((corner) => [corner.X(), corner.Y(), corner.Z()]);
    const size = Math.max(...bounds[1].map((high, axis) => high - bounds[0][axis]));
    if (found.some((corner, side) => corner.some((value, axis) => Math.abs(value - bounds[side][axis]) > 1e-6 * size + 2e-7))) {
      failed += 1;
      console.log(`${name}: bounds ${JSON.stringify(found)}, expected ${JSON.stringify(bounds)}`);
    }
  } catch (error) {
    failed += 1;
    console.log(`${name}: ${error.message ?? error}`);
  }
}
console.log(`OpenCASCADE agrees on ${compared - failed} of ${compared} measured cases; no body of its own for: ${skipped.join(", ")}`);
process.exit(failed ? 1 : 0);
