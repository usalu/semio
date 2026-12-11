import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { glMatrix, mat4, vec3 } from "gl-matrix";

const [fixture, geometrySource, reportSource, generated, rustc] = process.argv.slice(2);
const vectors = JSON.parse(readFileSync(fixture, "utf8"));
glMatrix.setMatrixArrayType(Array);
const radians = degrees => degrees * Math.PI / 180;

function sample(node, frame) {
  switch (node.node) {
    case "transform": {
      const next = mat4.translate(mat4.create(), frame, node.translation);
      mat4.rotateZ(next, next, radians(node.rotationDeg[2]));
      mat4.rotateY(next, next, radians(node.rotationDeg[1]));
      mat4.rotateX(next, next, radians(node.rotationDeg[0]));
      return sample(node.child, next);
    }
    case "boolean": {
      if (node.operator !== "Union" || !node.children.length) return null;
      const children = node.children.map(child => sample(child, frame));
      return children.every(Boolean) ? children.flat() : null;
    }
    case "primitive": {
      const { width, height, depth, radius } = node.parameters;
      if (Object.values(node.parameters).some(value => !Number.isFinite(value) || value < 0)) return null;
      let points;
      switch (node.kind) {
        case "box":
          points = [0, width].flatMap(x => [0, height].flatMap(y => [0, depth].map(z => [x, y, z])));
          break;
        case "cylinder":
          points = [0, height].flatMap(y => Array.from({ length: 360 }, (_, step) =>
            [radius * (1 + Math.cos(radians(step))), y, radius * (1 + Math.sin(radians(step)))]));
          break;
        case "sphere":
          points = [[0, 1, 1], [2, 1, 1], [1, 0, 1], [1, 2, 1], [1, 1, 0], [1, 1, 2]]
            .map(point => point.map(axis => axis * radius));
          break;
        default: return null;
      }
      return points.map(point => vec3.transformMat4(vec3.create(), point, frame));
    }
    default: return null;
  }
}

for (const { id, geometry, expected, bound } of vectors) {
  const points = bound ? null : sample(geometry, mat4.create());
  const status = !points ? "UnverifiedBasis" : points.every(point => Math.abs(point[2]) <= 1e-12) ? "Pass" : "Fail";
  assert.equal(status, expected, id);
}

const geometry = readFileSync(geometrySource, "utf8");
const report = readFileSync(reportSource, "utf8");
const section = (start, end) => {
  const first = geometry.indexOf(start);
  const last = geometry.indexOf(end, first + start.length);
  assert(first >= 0 && last >= 0, start);
  return geometry.slice(first, last);
};
const float = value => String(value).includes("e") || !Number.isInteger(value) ? String(value) : value + ".0";
const array = values => "[" + values.map(float).join(",") + "]";
const literal = node => {
  switch (node.node) {
    case "primitive":
      return "GeometryNode::Primitive{kind:" + JSON.stringify(node.kind) + ".into(),parameters:[" +
        Object.entries(node.parameters).map(([key, value]) => "(" + JSON.stringify(key) + ".into()," + float(value) + ")").join(",") + "].into_iter().collect()}";
    case "transform":
      return "GeometryNode::Transform{translation:" + array(node.translation) + ",rotation_deg:" + array(node.rotationDeg) +
        ",child:Box::new(" + literal(node.child) + ")}";
    case "boolean":
      return "GeometryNode::Boolean{operator:BooleanOperator::" + node.operator + ",children:vec![" +
        node.children.map(literal).join(",") + "]}";
    case "reference":
      return "GeometryNode::Reference";
    default:
      throw new Error(node.node);
  }
};

const harness = [
  "use std::collections::BTreeMap;",
  "type IdMap<V> = BTreeMap<String,V>;",
  "pub enum GeometryNode { Primitive{kind:String,parameters:IdMap<f64>}, Transform{translation:V3, rotation_deg:V3, child:Box<Self>}, Boolean{operator:BooleanOperator,children:Vec<Self>}, Reference }",
  "#[derive(PartialEq, Copy, Clone)] pub enum BooleanOperator { Union, Difference }",
  "pub struct BoundingBox { min:V3, max:V3 }",
  section("pub enum SolidError", "/// 🧮️ Solid volume"),
  section("pub type V3", "type Spans"),
  section("const IDENTITY", "enum Solid"),
  section("fn mul(", "fn build(").replaceAll("crate::IdMap", "IdMap"),
  section("impl Primitive {", "    fn chord(") + "}",
  "#[derive(Debug,PartialEq,Eq)] enum CheckStatus { Pass, Fail, UnverifiedBasis }",
  "#[derive(Default)] struct CheckReport { checks: Vec<(String,CheckStatus)> }",
  "impl CheckReport { fn push(&mut self, value: (String,CheckStatus)) { self.checks.push(value); } }",
  "#[derive(Default)] struct GeometryCatalogue { objects: IdMap<GeometryObject> }",
  "struct GeometryObject { symbolic: Option<GeometryNode>, parameter_bindings: IdMap<String> }",
  "#[derive(Default)] struct Iso16757Snapshot { geometry: GeometryCatalogue }",
  "fn assess(id:String,_:&str,_:&str,_:(),_:(),_:(),status:CheckStatus,_:(),_:(),_:Vec<()>) -> (String,CheckStatus) { (id,status) }",
  "fn copy(_:&str,_:&str) {} fn q_dim(_:f64) {} fn subject(_:&str,_:String,_:&str,_:&str) {}",
  report.slice(report.indexOf("pub(super) fn"), report.indexOf("#[cfg(test)]")).replace("pub(super) fn", "fn"),
  "fn main() {",
  ...vectors.map(({ id, geometry, expected, bound }) =>
    "{ let mut doc = Iso16757Snapshot::default(); let parameters = " +
    (bound ? '[("depth".into(),"variableDepth".into())].into_iter().collect()' : "IdMap::new()") +
    "; doc.geometry.objects.insert(" + JSON.stringify(id) + ".into(), GeometryObject{symbolic:Some(" + literal(geometry) +
    "),parameter_bindings:parameters}); let mut report = CheckReport::default(); check_symbolic_plane(&doc,&mut report); " +
    "assert_eq!(report.checks, vec![(" + JSON.stringify("iso16757.5.geometry.symbolicPlane." + id) +
    ".into(),CheckStatus::" + expected + ")]); }"),
  "}",
].join("\n");
mkdirSync(generated, { recursive: true });
const source = join(generated, "iso16757-symbolic-plane.rs");
const binary = join(generated, "iso16757-symbolic-plane");
writeFileSync(source, harness);
for (const [command, arguments_] of [[rustc, ["--edition", "2024", "-o", binary, source]], [binary, []]]) {
  const result = spawnSync(command, arguments_, { stdio: "inherit" });
  if (result.error) throw result.error;
  assert.equal(result.status, 0);
}
console.log("Rust report and gl-matrix agree on " + vectors.length + " symbolic plane cases.");

