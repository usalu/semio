#!/usr/bin/env repo
/** ⏱️ The budget the twin holds at its peak (the same claims as Rust, native sizes) for a mesh with normals, two texture
 * coordinate sets with seams of their own and tangents: `repo capacity run --memory=1024 -- repo <path> [columns]`. */
import draco3d from "draco3d";
import { decode } from "./prototype.mjs";

const encoderModule: any = await draco3d.createEncoderModule({});

/** 🏁️ A wavy grid cut into texture charts, so that points outnumber positions as in authored meshes. */
function grid(side: number) {
  const positions: number[] = [], normals: number[] = [], first: number[] = [], second: number[] = [], tangents: number[] = [], faces: number[] = [];
  const seen = new Map<string, number>();
  const vertex = (x: number, y: number, chart: number, other: number) => {
    const key = `${x},${y},${chart},${other}`;
    let at = seen.get(key);
    if (at === undefined) {
      at = seen.size;
      seen.set(key, at);
      positions.push(x, y, Math.sin(x * 0.1) * Math.cos(y * 0.1) * 5);
      normals.push(Math.sin(x * 0.1) * 0.3, Math.cos(y * 0.1) * 0.3, 0.9);
      first.push((x % 64) / 64 + chart, y / side);
      second.push(x / side, (y % 96) / 96 + other);
      tangents.push(1, Math.sin(x * 0.07), 0, 1);
    }
    return at;
  };
  for (let y = 0; y < side; y++) for (let x = 0; x < side; x++) {
    const chart = Math.floor(x / 64), other = Math.floor(y / 96);
    const [a, b, c, d] = [[x, y], [x + 1, y], [x, y + 1], [x + 1, y + 1]].map(([u, v]) => vertex(u, v, chart, other));
    faces.push(a, b, c, c, b, d);
  }
  return { faces, points: seen.size, attributes: [["POSITION", 3, positions, 14], ["NORMAL", 3, normals, 10], ["TEX_COORD", 2, first, 12], ["TEX_COORD", 2, second, 12], ["GENERIC", 4, tangents, 10]] as const };
}

const side = Number(process.argv[2] ?? 316);
const mesh = grid(side);
for (const [method, speed] of [["MESH_EDGEBREAKER_ENCODING", 0], ["MESH_EDGEBREAKER_ENCODING", 7], ["MESH_SEQUENTIAL_ENCODING", 0]] as const) {
  const builder = new encoderModule.MeshBuilder(), source = new encoderModule.Mesh(), buffer = new encoderModule.DracoInt8Array();
  builder.AddFacesToMesh(source, mesh.faces.length / 3, new Uint32Array(mesh.faces));
  const ids = mesh.attributes.map(([kind, components, values]) => builder.AddFloatAttribute(source, encoderModule[kind], mesh.points, components, new Float32Array(values)));
  const encoder = new encoderModule.ExpertEncoder(source);
  encoder.SetEncodingMethod(encoderModule[method]);
  encoder.SetSpeedOptions(speed, speed);
  mesh.attributes.forEach(([, , , bits], at) => encoder.SetAttributeQuantization(ids[at], bits));
  const length = encoder.EncodeToDracoBuffer(true, buffer);
  const bytes = new Uint8Array(length);
  for (let at = 0; at < length; at++) bytes[at] = buffer.GetValue(at) & 255;
  for (const object of [buffer, encoder, source, builder]) encoderModule.destroy(object);
  const started = performance.now();
  const result = decode(bytes, { faces: 1 << 23, points: 1 << 23, bytes: 2 ** 31 }, ids);
  const triangles = result.indices.length / 3;
  console.log(`${method} speed ${speed}: ${triangles} triangles, ${result.points} points, stream ${length} bytes, peak ${result.peak} bytes = ${(result.peak / triangles).toFixed(1)} bytes per triangle, twin ${(performance.now() - started).toFixed(0)} ms`);
}
