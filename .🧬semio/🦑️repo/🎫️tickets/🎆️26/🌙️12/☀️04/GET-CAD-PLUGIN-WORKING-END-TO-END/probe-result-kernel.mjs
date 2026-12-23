import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
const require = createRequire(join(process.cwd(), "✏️s/package.json"));
const entry = require.resolve("brepjs-opencascade");
const init = (await import(entry)).default;
const oc = await init({ wasmBinary: readFileSync(join(dirname(entry), "brepjs_single.wasm")), locateFile: (f) => join(dirname(entry), f) });
const make = (base, ...args) => {
  const names = [base, ...Array.from({ length: 30 }, (_, i) => `${base}_${i + 1}`)];
  let last;
  for (const n of names) if (oc[n]) try { return new oc[n](...args); } catch (e) { last = e; }
  throw new Error(`${base}: ${last?.message}`);
};
const call = (cls, method, ...args) => {
  let last;
  for (const n of [method, `${method}_1`, `${method}_2`]) if (oc[cls][n]) try { return oc[cls][n](...args); } catch (e) { last = e; }
  throw new Error(`${cls}.${method}: ${last?.message}`);
};
const P = (p) => make("gp_Pnt", ...p);
const edge = (a, b) => make("BRepBuilderAPI_MakeEdge", P(a), P(b)).Edge();
const wire = (pts) => { const w = make("BRepBuilderAPI_MakeWire"); for (let i = 1; i < pts.length; i++) w.Add_1(edge(pts[i - 1], pts[i])); return w.Wire(); };
const box = (o, e) => make("BRepPrimAPI_MakeBox", P(o), ...e).Shape();
const prism = (s, v) => make("BRepPrimAPI_MakePrism", s, make("gp_Vec", ...v), false, true).Shape();
const range = () => make("Message_ProgressRange");
const op = (name, a, b) => make(`BRepAlgoAPI_${name}`, a, b, range()).Shape();
const list = (s, type) => { const out = []; for (const e = make("TopExp_Explorer", s, oc.TopAbs_ShapeEnum[`TopAbs_${type}`], oc.TopAbs_ShapeEnum.TopAbs_SHAPE); e.More(); e.Next()) out.push(e.Current()); return out; };
const mass = (s, kind) => { const g = make("GProp_GProps"); if (kind === "length") call("BRepGProp", "LinearProperties", s, g, false, false); else if (kind === "area") call("BRepGProp", "SurfaceProperties", s, g, false, false); else oc.BRepGProp.VolumeProperties_1(s, g, false, false, false); return g.Mass(); };
const report = (name, f) => { try { console.log(name, JSON.stringify(f())); } catch (e) { console.log(name, "FAILED", String(e.message).slice(0, 200)); } };
report("extrude line area 8", () => { const s = prism(wire([[0, 0, 0], [4, 0, 0]]), [0, 0, 2]); return [mass(s, "area"), list(s, "FACE").length]; });
report("extrude square area 24", () => { const s = prism(wire([[0, 0, 0], [2, 0, 0], [2, 2, 0], [0, 2, 0], [0, 0, 0]]), [0, 0, 3]); return [mass(s, "area"), list(s, "FACE").length]; });
report("explode box faces 6 area 24", () => { const f = list(box([0, 0, 0], [2, 2, 2]), "FACE"); return [f.length, f.reduce((a, s) => a + mass(s, "area"), 0)]; });
const half = () => box([-1, -1, 1], [6, 6, 3]);
report("trim/split box at z=1: 4 + 4", () => [op("Cut", box([0, 0, 0], [2, 2, 2]), half()), op("Common", box([0, 0, 0], [2, 2, 2]), half())].map((s) => [mass(s, "volume"), list(s, "SOLID").length]));
report("split bent polyline by two faces: 3 parts, 7", () => {
  const face = (a, b) => prism(edge(a, b), [0, 0, 2]);
  let s = wire([[0, 0, 0], [4, 0, 0], [4, 3, 0]]);
  s = op("Fuse", s, s);
  const cutters = [face([1, -1, -1], [1, 1, -1]), face([3, 2, -1], [5, 2, -1])];
  const pieces = cutters.flatMap((c) => []);
  const sec = cutters.map((c) => list(op("Section", wire([[0, 0, 0], [4, 0, 0], [4, 3, 0]]), c), "VERTEX").length);
  return { sectionVertices: sec, length: mass(wire([[0, 0, 0], [4, 0, 0], [4, 3, 0]]), "length") };
});
report("trim line by face: remaining length", () => { const s = op("Cut", edge([0, 0, 0], [4, 0, 0]), box([-1, -1, -1], [2, 2, 2])); return [mass(s, "length"), list(s, "EDGE").length]; });
report("split line by face: pieces", () => { const s = op("Common", edge([0, 0, 0], [4, 0, 0]), box([-1, -1, -1], [2, 2, 2])); return [mass(s, "length"), list(s, "EDGE").length]; });
report("join loop", () => { const w = wire([[0, 0, 0], [2, 0, 0], [2, 2, 0], [0, 2, 0], [0, 0, 0]]); return [mass(w, "length"), list(w, "EDGE").length, oc.BRep_Tool.IsClosed_1 ? oc.BRep_Tool.IsClosed_1(w) : null]; });
const bezier = () => { const a = make("TColgp_Array1OfPnt", 1, 4); [[0, 0, 0], [1, 2, 0], [3, -2, 0], [4, 0, 0]].forEach((p, i) => a.SetValue_1(i + 1, P(p))); const c = make("Geom_BezierCurve", a); return make("BRepBuilderAPI_MakeEdge", make("Handle_Geom_Curve", c)).Edge(); };
report("spline length, extrude area", () => { const e = bezier(); return [mass(e, "length"), mass(prism(e, [0, 0, 2]), "area")]; });
report("spline split at x=1 lengths", () => [op("Common", bezier(), box([-1, -2, -1], [2, 4, 2])), op("Cut", bezier(), box([-1, -2, -1], [2, 4, 2]))].map((s) => [mass(s, "length"), list(s, "EDGE").length]));
