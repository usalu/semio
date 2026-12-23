import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
const require = createRequire(join(process.cwd(), "package.json"));
const Ajv = require("ajv").default;
const THREE = require("three");
const spec = "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec";
const read = (path) => JSON.parse(readFileSync(join(spec, path), "utf8"));
const schema = read("🧬️schema/🔣️.json");
const ajv = new Ajv({ strict: false });
ajv.addSchema(schema);
const valid = (def) => ajv.getSchema(`${schema.$id}#/$defs/${def}`);
const fixture = (name) => read(`🧪️tests/🧫️fixtures/${name}/🔣️.json`).cases;
let failed = 0;
const report = (label, total, bad) => {
  failed += bad.length;
  console.log(`${label}: ${total - bad.length}/${total} agree${bad.map((n) => `\n  ${n}`).join("")}`);
};
const near = (a, b) => (Array.isArray(a) ? a.every((x, i) => near(x, b[i])) : Math.abs(a - b) <= 1e-9);
const v = (a) => new THREE.Vector3(...a);
const z = new THREE.Vector3(0, 0, 1);
const schemaCases = [
  ...fixture("🧩️expression-functions").filter((c) => !c.expect.decodeError).map((c) => [c.name, "expression", c.expr]),
  ...fixture("🖼️display-items").map((c) => [c.name, "displayItem", c.item]),
  ...fixture("🧲️scene-effects").map((c) => [c.name, "effect", c.effect]),
];
for (const c of fixture("🏷️named-definitions")) {
  for (const d of c.definitions) schemaCases.push([`${c.name} (${d.name})`, "expression", d.value]);
  if (c.expr) schemaCases.push([c.name, "expression", c.expr]);
  for (const [i, effect] of (c.effects ?? []).entries()) schemaCases.push([`${c.name} #${i}`, "effect", effect]);
}
const second = fixture("🪜️second-vocabulary");
for (const c of second) {
  if (c.kind === "repeats" && c.repeat !== true) schemaCases.push([c.name, "expression", c.repeat]);
  if (c.kind === "expression") schemaCases.push([c.name, "expression", c.expr]);
  for (const g of c.guards ?? []) schemaCases.push([`${c.name} (${g.name})`, "expression", g.expr]);
  if (c.kind === "wires") schemaCases.push([c.name, "effect", { mutation: "scene.wires", selection: { kind: "const", value: c.selection }, assignTo: { root: "context" } }]);
}
report("ajv accepts fixture inputs", schemaCases.length, schemaCases.filter(([, def, value]) => !valid(def)(value)).map(([name]) => name));
const refused = fixture("🧩️expression-functions").filter((c) => c.expect.decodeError);
const specs = second.filter((c) => c.spec);
report("ajv accepts whole fixture specs", specs.length, specs.filter((c) => !ajv.validate(schema.$id, c.spec)).map((c) => c.name));
const solid = second.filter((c) => c.kind === "rise" && c.expect);
report(
  "three reproduces sloped corner heights",
  solid.length,
  solid.filter((c) => {
    const { origin, extent, yaw = 0, rise } = c.part;
    const geometry = new THREE.BoxGeometry(...extent).translate(extent[0] / 2, extent[1] / 2, extent[2] / 2);
    geometry.applyMatrix4(new THREE.Matrix4().makeShear(0, 0, 0, (rise ?? 0) / extent[1], 0, 0));
    geometry.applyMatrix4(new THREE.Matrix4().makeRotationZ(yaw)).translate(...origin);
    geometry.computeBoundingBox();
    const { min, max } = geometry.boundingBox;
    return Math.abs(Math.min(...c.expect.cornerHeights) - min.z) > 1e-6 || Math.abs(Math.max(...c.expect.cornerHeights) - max.z) > 1e-6;
  }).map((c) => c.name),
);
const commits = second.filter((c) => c.kind === "commit");
const reflected = commits.filter((c) => c.expect.resolved.moved && c.action !== "transform.scale1d");
report(
  "three reproduces rotated, mirrored and scaled points",
  reflected.length,
  reflected.filter((c) => {
    const p = c.params;
    const image = (point) => {
      if (c.action === "transform.rotate") return v(point).sub(v(p.center)).applyAxisAngle(z, p.angle).add(v(p.center));
      if (c.action === "transform.scale3d") return v(point).sub(v(p.origin)).multiplyScalar(p.factor).add(v(p.origin));
      const normal = new THREE.Vector3(p.end[0] - p.start[0], p.end[1] - p.start[1], 0).cross(z).normalize();
      return v(point).applyMatrix4(new THREE.Matrix4().makeTranslation(...p.start).multiply(new THREE.Matrix4().set(1 - 2 * normal.x * normal.x, -2 * normal.x * normal.y, 0, 0, -2 * normal.x * normal.y, 1 - 2 * normal.y * normal.y, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1)).multiply(new THREE.Matrix4().makeTranslation(...v(p.start).negate().toArray())));
    };
    const scene = read("🧪️tests/🧫️fixtures/🪜️second-vocabulary/🔣️.json").scene.objects;
    return Object.entries(c.expect.resolved.moved).some(([id, expected]) => {
      const object = scene.find((o) => o.id === id);
      const source = object.points ?? [0, object.extent[2]].flatMap((w) => [[0, 0], [1, 0], [1, 1], [0, 1]].map(([a, b]) => [object.origin[0] + a * object.extent[0], object.origin[1] + b * object.extent[1], object.origin[2] + w]));
      return !near(expected, source.map((point) => image(point).toArray()));
    });
  }).map((c) => c.name),
);
report("ajv refuses undecodable inputs", refused.length, refused.filter((c) => valid("expression")(c.expr)).map((c) => c.name));
const outline = (points) => points.map(v).filter((p, i, all) => p.distanceTo(all[(i + all.length - 1) % all.length]) > 1e-6);
const planeOf = (ring) => {
  for (const b of ring) for (const c of ring) if (new THREE.Triangle(ring[0], b, c).getArea() > 1e-9) return new THREE.Plane().setFromCoplanarPoints(ring[0], b, c);
  return null;
};
const flatten = (ring, plane) => {
  const turn = new THREE.Quaternion().setFromUnitVectors(plane.normal, z);
  return ring.map((p) => p.clone().applyQuaternion(turn)).map((p) => new THREE.Vector2(p.x, p.y));
};
const defect = (points) => {
  const ring = outline(points);
  const plane = ring.length < 3 ? null : planeOf(ring);
  if (!plane) return "";
  if (ring.some((p) => Math.abs(plane.distanceToPoint(p)) > 1e-4)) return "nonPlanar";
  const edges = ring.map((p, i) => new THREE.Line3(p, ring[(i + 1) % ring.length]));
  return edges.some((a, i) => edges.some((b, j) => j > i + 1 && !(i === 0 && j === edges.length - 1) && a.distanceSqToLine3(b) <= 1e-12)) ? "selfIntersecting" : "";
};
const shaped = fixture("🧩️expression-functions").filter((c) => ["polygonArea", "polygonDefect"].includes(c.expr.function) && c.expect.value !== null);
report(
  "three reproduces polygon areas and defects in any plane",
  shaped.length,
  shaped.filter((c) => {
    const points = c.expr.args[0].value;
    if (c.expr.function === "polygonDefect") return defect(points) !== c.expect.value;
    const ring = outline(points);
    return !near(c.expect.value, Math.abs(THREE.ShapeUtils.area(flatten(ring, planeOf(ring)))));
  }).map((c) => c.name),
);
const swept = fixture("🖼️display-items").filter((c) => c.item.sweep && c.expect.visible);
report(
  "three reproduces swept angle ends",
  swept.filter((c) => c.expect.to).length,
  swept.filter((c) => c.expect.to).filter((c) => {
    const [center, from] = [c.item.center.value, c.item.from.value];
    return !near(c.expect.to, v(from).sub(v(center)).applyAxisAngle(z, c.expect.sweep).add(v(center)).toArray());
  }).map((c) => c.name),
);
const entry = require.resolve(join(process.cwd(), "✏️s/node_modules/brepjs-opencascade"));
const oc = await (await import(entry)).default({ wasmBinary: readFileSync(join(dirname(entry), "brepjs_single.wasm")), locateFile: (name) => join(dirname(entry), name) });
const point = (p) => new oc.gp_Pnt_3(...p);
const edge = (piece) => {
  if (piece.kind === "line") return new oc.BRepBuilderAPI_MakeEdge_3(point(piece.from), point(piece.to)).Edge();
  if (piece.kind === "arc") {
    const arm = v(piece.from).sub(v(piece.center));
    const frame = new oc.gp_Ax2_2(point(piece.center), new oc.gp_Dir_5(...piece.normal), new oc.gp_Dir_5(...arm.toArray()));
    const circle = new oc.gp_Circ_2(frame, arm.length());
    return new oc.BRepBuilderAPI_MakeEdge_9(circle, 0, piece.sweep).Edge();
  }
  const poles = new oc.TColgp_Array1OfPnt_2(1, piece.controls.length);
  const weights = new oc.TColStd_Array1OfReal_2(1, piece.controls.length);
  piece.controls.forEach((p, i) => {
    poles.SetValue_1(i + 1, point(p));
    weights.SetValue_1(i + 1, piece.weights[i]);
  });
  return new oc.BRepBuilderAPI_MakeEdge_24(new oc.Handle_Geom_Curve_2(new oc.Geom_BezierCurve_2(poles, weights))).Edge();
};
const curves = fixture("📏️selection-measures").filter((c) => c.expect.area !== null && (c.object.points || c.object.pieces));
report(
  "OpenCASCADE reproduces enclosed areas and normals",
  curves.length,
  curves.filter((c) => {
    const pieces = c.object.pieces ?? c.object.points.slice(1).map((to, i) => ({ kind: "line", from: c.object.points[i], to }));
    const wire = new oc.BRepBuilderAPI_MakeWire_1();
    for (const piece of pieces) wire.Add_1(edge(piece));
    const face = new oc.BRepBuilderAPI_MakeFace_15(wire.Wire(), true).Face();
    const props = new oc.GProp_GProps_1();
    oc.BRepGProp.SurfaceProperties_1(face, props, false, false);
    const surface = new oc.BRepAdaptor_Surface_2(face, true);
    const axis = surface.Plane().Axis().Direction();
    const along = v([axis.X(), axis.Y(), axis.Z()]).dot(v(c.expect.normal));
    return Math.abs(props.Mass() - c.expect.area) > 1e-6 || Math.abs(Math.abs(along) - 1) > 1e-6;
  }).map((c) => c.name),
);
const contour = (points) => points.map((p) => new THREE.Vector2(p[0], p[1]));
const functions = {
  add: (a, b) => v(a).add(v(b)),
  sub: (a, b) => v(a).sub(v(b)),
  scale: (a, s) => v(a).multiplyScalar(s),
  dot: (a, b) => v(a).dot(v(b)),
  cross: (a, b) => v(a).cross(v(b)),
  length: (a) => v(a).length(),
  normalize: (a) => v(a).normalize(),
  distance: (a, b) => v(a).distanceTo(v(b)),
  midpoint: (a, b) => v(a).lerp(v(b), 0.5),
  lerp: (a, b, t) => v(a).lerp(v(b), t),
  rotateZ: (a, angle) => v(a).applyAxisAngle(z, angle),
  perpendicular2d: (a) => v([a[0], a[1], 0]).applyAxisAngle(z, Math.PI / 2),
  projectOnSegment: (p, a, b) => new THREE.Line3(v(a), v(b)).closestPointToPoint(v(p), true, new THREE.Vector3()),
  parameterOnSegment: (p, a, b) => THREE.MathUtils.clamp(new THREE.Line3(v(a), v(b)).closestPointToPointParameter(v(p), false), 0, 1),
  angle2d: (a, b) => new THREE.Vector2(b[0] - a[0], b[1] - a[1]).angle(),
  polygonArea: (points) => Math.abs(THREE.ShapeUtils.area(flatten(outline(points), planeOf(outline(points))))),
  polygonPerimeter: (points) => points.reduce((sum, p, i) => sum + v(p).distanceTo(v(points[(i + 1) % points.length])), 0),
  clamp: (x, low, high) => THREE.MathUtils.clamp(x, low, high),
  radians: (x) => THREE.MathUtils.degToRad(x),
  degrees: (x) => THREE.MathUtils.radToDeg(x),
};
const plain = fixture("🧩️expression-functions").filter((c) => c.expr.kind === "call" && functions[c.expr.function] && c.expect.value !== null && c.expr.args.every((a) => a.kind === "const"));
report(
  "three reproduces vector, segment and polygon values",
  plain.length,
  plain.filter((c) => {
    let got = functions[c.expr.function](...c.expr.args.map((a) => a.value));
    if (got?.isVector3) got = got.toArray();
    if (c.expr.function === "angle2d" && got > Math.PI) got -= 2 * Math.PI;
    return !near(c.expect.value, got);
  }).map((c) => c.name),
);
const mitred = fixture("📐️mitred-parts");
const loops = mitred.filter((c) => c.kind === "loop");
const boxes = loops.flatMap((c) => c.parts.map((part, i) => ({ name: `${c.name} #${i}`, part, expect: c.expect.parts[i] })));
report("ajv accepts mitred boxes", boxes.length, boxes.filter((b) => !valid("box")(b.part)).map((b) => b.name));
report(
  "three reproduces mitred corners and volumes",
  boxes.length,
  boxes.filter(({ part: { origin, extent, yaw, mitre }, expect }) => {
    const geometry = new THREE.BoxGeometry(...extent).translate(extent[0] / 2, extent[1] / 2, extent[2] / 2);
    const at = geometry.getAttribute("position");
    for (let i = 0; i < at.count; i++) {
      const shift = at.getX(i) > extent[0] / 2 ? mitre[1] : mitre[0];
      at.setX(i, at.getX(i) + (shift * at.getY(i)) / extent[1]);
    }
    geometry.applyMatrix4(new THREE.Matrix4().makeRotationZ(yaw)).translate(...origin);
    const point = (i) => new THREE.Vector3().fromBufferAttribute(at, geometry.index.getX(i));
    let volume = 0;
    for (let i = 0; i < geometry.index.count; i += 3) volume += point(i).dot(point(i + 1).cross(point(i + 2))) / 6;
    const corners = Array.from({ length: at.count }, (_, i) => new THREE.Vector3().fromBufferAttribute(at, i));
    return Math.abs(volume - expect.volume) > 1e-5 || expect.corners.some((c) => !corners.some((p) => p.distanceTo(v(c)) < 1e-5));
  }).map((b) => b.name),
);
const { NURBSCurve } = await import(require.resolve("three/examples/jsm/curves/NURBSCurve.js"));
const { findSpan, calcBasisFunctions } = await import(require.resolve("three/examples/jsm/curves/NURBSUtils.js"));
const evenly = (knots, controls, degree, count) => {
  const curve = new NURBSCurve(degree, knots, controls.map((p) => new THREE.Vector4(...p, 1)), degree, controls.length);
  return Array.from({ length: count }, (_, i) => curve.getPoint(i / (count - 1), new THREE.Vector3()).toArray());
};
const periodic = (n, degree) => Array.from({ length: n + 2 * degree + 1 }, (_, i) => i - degree);
const controlSpline = (points, degree, closed, count) => {
  const n = points.length;
  const open = [...Array(degree + 1).fill(0), ...Array.from({ length: n - degree - 1 }, (_, i) => (i + 1) / (n - degree)), ...Array(degree + 1).fill(1)];
  return evenly(closed ? periodic(n, degree) : open, closed ? [...points, ...points.slice(0, degree)] : points, degree, count);
};
const solve = (matrix, points) => {
  const rows = matrix.map((row, i) => [...row, ...points[i]]);
  const n = rows.length;
  for (let col = 0; col < n; col++) {
    const best = rows.map((row, i) => [i < col ? -1 : Math.abs(row[col]), i]).sort((a, b) => b[0] - a[0])[0][1];
    [rows[col], rows[best]] = [rows[best], rows[col]];
    for (let i = 0; i < n; i++) if (i !== col) rows[i] = rows[i].map((x, k) => x - (rows[i][col] / rows[col][col]) * rows[col][k]);
  }
  return rows.map((row, i) => row.slice(n).map((x) => x / row[i]));
};
const throughSpline = (points, closed, count) => {
  const n = points.length;
  const degree = Math.min(n - 1, 3);
  const steps = (closed ? points : points.slice(1)).map((_, i) => Math.sqrt(v(points[i]).distanceTo(v(points[(i + 1) % n]))));
  const total = steps.reduce((a, b) => a + b);
  const params = points.map((_, i) => (steps.slice(0, i).reduce((a, b) => a + b, 0) / total) * (closed ? n : 1));
  const averaged = [...Array(degree + 1).fill(0), ...Array.from({ length: n - degree - 1 }, (_, j) => params.slice(j + 1, j + 1 + degree).reduce((a, b) => a + b) / degree), ...Array(degree + 1).fill(1)];
  const knots = closed ? periodic(n, degree) : averaged;
  const size = closed ? n + degree : n;
  const matrix = params.map((u) => {
    const span = findSpan(degree, u, knots);
    const row = Array(n).fill(0);
    calcBasisFunctions(span, u, degree, knots).forEach((weight, k) => {
      if (span - degree + k < size) row[(span - degree + k) % n] += weight;
    });
    return row;
  });
  const controls = solve(matrix, points);
  return evenly(knots, closed ? [...controls, ...controls.slice(0, degree)] : controls, degree, count);
};
const splines = fixture("🧩️expression-functions").filter((c) => ["bsplinePoints", "interpolatedPoints"].includes(c.expr.function) && c.expect.value !== null);
report(
  "three reproduces sampled control-point and interpolated splines",
  splines.length,
  splines.filter((c) => !near((c.expr.function === "bsplinePoints" ? controlSpline : throughSpline)(...c.expr.args.map((a) => a.value)), c.expect.value)).map((c) => c.name),
);
const corners = JSON.parse(readFileSync("✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧫️fixtures/📐️curve-corners/🔣️.json", "utf8")).cases.filter((c) => c.expect.center);
report(
  "three reproduces fillet arcs: ends on the tangent points, tangent to both curves, same length",
  corners.length,
  corners.filter(({ expect }) => {
    const center = v(expect.center);
    const [from, to] = expect.tangentPoints.map((p) => v(p).sub(center));
    const turn = Math.sign(from.x * to.y - from.y * to.x);
    const angle = (a) => Math.atan2(a.y, a.x);
    const arc = new THREE.EllipseCurve(center.x, center.y, expect.radius, expect.radius, angle(from), angle(to), turn < 0, 0);
    const ends = [0, 1].map((at) => arc.getPoint(at));
    const straight = expect.ends.map((end, i) => v(end).distanceTo(v(expect.tangentPoints[i])));
    const touching = [0, 1].every((i) => Math.abs(v(expect.tangentPoints[i]).sub(v(expect.ends[i])).dot(i ? to : from)) < 1e-6);
    return !touching || ends.some((p, i) => p.distanceTo(new THREE.Vector2(...expect.tangentPoints[i].slice(0, 2))) > 1e-6) || Math.abs(arc.getLength() + straight[0] + straight[1] - expect.length) > 1e-4;
  }).map((c) => c.name),
);
process.exit(failed ? 1 : 0);
