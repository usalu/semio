/** 🧪️ Independently checks the neutral durable-mesh wire cases using Three.js geometry views. */
import assert from "node:assert/strict";
import { BufferGeometry, Float32BufferAttribute, Uint32BufferAttribute } from "three";

const [path] = process.argv.slice(2);
if (!path) throw Error("Provide the mesh fixture path");
const cases = await Bun.file(path).json();
const packedIndexTag = 131;

function accepts(leaves) {
  const values = Array.from({ length: 12 }, () => []);
  let prior = 0;
  try {
    for (const leaf of leaves) {
      const field = leaf.tag & 127;
      if (field >= values.length || field < prior) return false;
      prior = field;
      const bytes = Buffer.concat([
        Buffer.from((leaf.words ?? []).flatMap(word => {
          const raw = Buffer.alloc(4);
          raw.writeUInt32LE(word);
          return [...raw];
        })),
        Buffer.from(leaf.bytes ?? []),
      ]);
      if (leaf.tag === packedIndexTag) {
        if (bytes.length < 4 || (bytes.length - 4) % 2 !== 0) return false;
        const base = bytes.readUInt32LE(0);
        for (let offset = 4; offset < bytes.length; offset += 2) {
          values[field].push((base + bytes.readInt16LE(offset)) >>> 0);
        }
      } else if (leaf.tag === 11) {
        new TextDecoder("utf-8", { fatal: true }).decode(bytes);
      } else if (leaf.tag < 10) {
        if (bytes.length % 4 !== 0) return false;
        for (let offset = 0; offset < bytes.length; offset += 4) {
          values[field].push(field === 3 ? bytes.readUInt32LE(offset) : bytes.readFloatLE(offset));
        }
      } else if (leaf.tag !== 10) {
        return false;
      }
    }
  } catch {
    return false;
  }
  if (values[0].length % 3 !== 0 || values[3].length % 3 !== 0) return false;
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(values[0], 3));
  geometry.setIndex(new Uint32BufferAttribute(values[3], 1));
  const vertices = geometry.getAttribute("position").count;
  const triangles = geometry.getIndex().count / 3;
  const matches = (field, ...sizes) => values[field].length === 0 || sizes.includes(values[field].length);
  return geometry.getIndex().array.every(index => index < vertices)
    && matches(1, vertices * 3)
    && matches(2, vertices * 3, vertices * 4)
    && matches(4, vertices * 2)
    && matches(5, triangles)
    && matches(6, vertices);
}

for (const row of cases) assert.equal(accepts(row.leaves), row.valid, row.name);
console.log(JSON.stringify({ cases: cases.length, accepted: cases.filter(row => row.valid).length }));
