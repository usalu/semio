import { strict as assert } from "node:assert";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import type { BufferGeometry, Mesh } from "three";

type MeshWitness = { triangles: number; nondegenerate: number; surfaceArea: number; bounds: [[number, number, number], [number, number, number]] };

function meshWitness(geometries: BufferGeometry[]): MeshWitness {
  const min = [Infinity, Infinity, Infinity], max = [-Infinity, -Infinity, -Infinity];
  let triangles = 0, nondegenerate = 0, surfaceArea = 0;
  for (const geometry of geometries) {
    const positions = geometry.getAttribute("position"), indices = geometry.getIndex();
    assert.ok(positions && positions.itemSize === 3 && positions.count >= 3, "missing mesh positions");
    const count = indices ? indices.count : positions.count;
    assert.equal(count % 3, 0, "mesh indices are not triangles");
    const vertex = (i: number) => {
      const index = indices ? indices.getX(i) : i;
      assert.ok(Number.isInteger(index) && index >= 0 && index < positions.count, "mesh index outside vertex array");
      const point = [positions.getX(index), positions.getY(index), positions.getZ(index)];
      assert.ok(point.every(Number.isFinite), "mesh has non-finite coordinates");
      for (let axis = 0; axis < 3; axis++) { min[axis] = Math.min(min[axis]!, point[axis]!); max[axis] = Math.max(max[axis]!, point[axis]!); }
      return point;
    };
    for (let i = 0; i < count; i += 3) {
      const a = vertex(i), b = vertex(i + 1), c = vertex(i + 2);
      const u = b.map((x, axis) => x - a[axis]!), v = c.map((x, axis) => x - a[axis]!);
      const doubleArea = Math.hypot(u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!);
      if (doubleArea > 1e-12) nondegenerate++;
      surfaceArea += doubleArea / 2;
      triangles++;
    }
  }
  assert.ok(triangles > 0 && nondegenerate > 0, "export contains no nondegenerate triangles");
  return { triangles, nondegenerate, surfaceArea, bounds: [min as MeshWitness["bounds"][0], max as MeshWitness["bounds"][1]] };
}

/** 🧊️ Parses downloaded geometry with independent Three.js loaders and validates its physical topology. */
export function inspectCadMesh(format: "OBJ" | "STL", bytes: Uint8Array): MeshWitness {
  assert.ok(bytes.length > 0, "empty export");
  if (format === "OBJ") {
    const geometries: BufferGeometry[] = [];
    const root = new OBJLoader().parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
    root.traverse(node => { if ((node as Mesh).isMesh) geometries.push((node as Mesh).geometry); });
    return meshWitness(geometries);
  }
  const data = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer;
  const binaryCount = bytes.length >= 84 ? new DataView(data).getUint32(80, true) : 0;
  if (bytes.length !== 84 + 50 * binaryCount) {
    const text = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
    assert.match(text, /^\s*solid(?:\s|$)/u, "invalid STL header or binary extent");
    assert.match(text, /endsolid(?:\s|$)/u, "truncated ASCII STL");
  }
  return meshWitness([new STLLoader().parse(data)]);
}

/** 📐️ Validates the STEP exchange envelope, entity references and a nonempty solid topology. */
export function inspectCadStep(bytes: Uint8Array) {
  const text = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  assert.match(text, /^\s*ISO-10303-21\s*;/u);
  assert.match(text, /END-ISO-10303-21\s*;\s*$/u);
  assert.match(text, /\bFILE_SCHEMA\s*\(/u);
  const section = /\bDATA\s*;([\s\S]*?)\bENDSEC\s*;/u.exec(text);
  assert.ok(section, "missing STEP DATA section");
  const statements: string[] = []; let current = "", quoted = false;
  const data = section[1]!;
  for (let i = 0; i < data.length; i++) {
    const char = data[i]!;
    if (char === "'") {
      if (quoted && data[i + 1] === "'") { current += "  "; i++; continue; }
      quoted = !quoted; current += " "; continue;
    }
    if (char === ";" && !quoted) { if (current.trim()) statements.push(current.trim()); current = ""; }
    else current += quoted ? " " : char;
  }
  assert.ok(!quoted && !current.trim(), "unterminated STEP entity");
  const ids = new Set<number>(), references: number[] = [], types = new Map<number, string>(), links = new Map<number, number[]>();
  let points = 0, shells = 0, solids = 0;
  for (const statement of statements) {
    const row = /^#(\d+)\s*=\s*([A-Z][A-Z0-9_]*)\s*\(([\s\S]*)\)$/u.exec(statement);
    assert.ok(row, `malformed STEP entity: ${statement.slice(0, 100)}`);
    const id = Number(row[1]); assert.ok(Number.isSafeInteger(id) && id > 0 && !ids.has(id), "invalid or duplicate STEP id"); ids.add(id); types.set(id, row[2]!);
    const targets = [...row[3]!.matchAll(/#(\d+)/gu)].map(reference => Number(reference[1]));
    links.set(id, targets); references.push(...targets);
    if (row[2] === "CARTESIAN_POINT") {
      const point = /,\s*\(\s*([^()]*)\s*\)\s*$/u.exec(row[3]!);
      assert.ok(point, "invalid STEP point");
      const tokens = point[1]!.split(",").map(value => value.trim());
      assert.equal(tokens.length, 3);
      assert.ok(tokens.every(value => /^[+-]?(?:\d+\.?\d*|\.\d+)(?:[Ee][+-]?\d+)?$/u.test(value) && Number.isFinite(Number(value))), "invalid STEP point coordinate"); points++;
    }
    if (row[2] === "CLOSED_SHELL") shells++;
    if (row[2] === "MANIFOLD_SOLID_BREP") solids++;
  }
  assert.ok(points >= 3 && shells > 0 && solids > 0, "STEP lacks solid topology");
  assert.ok(references.every(id => ids.has(id)), "STEP references missing entities");
  for (const [id, type] of types) {
    const targets = links.get(id)!;
    if (type === "MANIFOLD_SOLID_BREP") assert.ok(targets.length > 0 && targets.every(target => types.get(target) === "CLOSED_SHELL"), "STEP solid lacks its closed shell");
    if (type === "CLOSED_SHELL") assert.ok(targets.length > 0 && targets.every(target => types.get(target) === "ADVANCED_FACE"), "STEP shell lacks its faces");
  }
  return { entities: ids.size, references: references.length, points, shells, solids };
}

/** ⚖️ The same selected scene exported as OBJ and STL must have the same triangle count and bounds. */
export function compareCadMeshes(left: MeshWitness, right: MeshWitness) {
  assert.equal(left.triangles, right.triangles, "OBJ and STL triangle counts differ");
  assert.ok(Math.abs(left.surfaceArea - right.surfaceArea) <= 1e-5 * Math.max(1, left.surfaceArea, right.surfaceArea), "OBJ and STL surface area differs");
  for (let end = 0; end < 2; end++) for (let axis = 0; axis < 3; axis++) {
    const a = left.bounds[end]![axis]!, b = right.bounds[end]![axis]!;
    assert.ok(Math.abs(a - b) <= 1e-5 * Math.max(1, Math.abs(a), Math.abs(b)), "OBJ and STL geometry bounds differ");
  }
}
