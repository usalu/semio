import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [candidate, expectedInventory] = Bun.argv.slice(2);
if (!candidate || !/^[a-z][a-z0-9-]*$/.test(candidate) || !/^[a-f0-9]{64}$/.test(expectedInventory ?? "")) throw Error("Expected candidate and inventory SHA-256");
const generated = join(import.meta.dir, "🗑️generated");
const stage = join(generated, candidate);
const digest = (data: Uint8Array) => createHash("sha256").update(data).digest("hex");
const inventory = readFileSync(join(stage, "inventory.json"));
if (digest(inventory) !== expectedInventory) throw Error("Candidate inventory changed");
const slabPath = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧊️element-solids/⬜️slabs/🦀️.rs";
const expected = (JSON.parse(inventory.toString("utf8")) as [string, string | null, string, string][]).find(row => row[0] === slabPath)?.[2];
const slab = readFileSync(join(stage, "tree", slabPath));
if (digest(slab) !== expected) throw Error("Slab stage changed");
const warm = readFileSync("🧰️framework/🔨️modules/📐️geometry/➰️loops/🦀️.rs");
if (digest(warm) !== "a80c56c95fe44c51479c0500bf3b14925118e6122caca8a060a0290eecc8c3f4") throw Error("Warm reversal preimage changed");

function functionBlock(text: string, marker: string) {
  const start = text.indexOf(marker);
  const end = text.indexOf("\n}", start);
  if (start < 0 || end < start || text.indexOf(marker, start + marker.length) !== -1) throw Error("Source helper boundary changed: " + marker);
  return text.slice(start, end + 2);
}

interface Ring {
  points: [number, number][];
  bulges: number[];
  reversed: boolean;
  point_indices: number[];
  bulge_indices: number[];
}

function literal(v: number): string {
  if (!Number.isFinite(v)) throw Error("Ring fixture coordinate must be finite");
  if (Object.is(v, -0)) return "-0.0";
  return Number.isInteger(v) ? v.toFixed(1) : String(v);
}

const vectors: Ring[] = JSON.parse(readFileSync(join(import.meta.dir, "ifc-slab-authored-ring.json"), "utf8"));
const fixtures = vectors.map(({points, bulges, reversed, point_indices, bulge_indices}) => {
  if (![bulges, point_indices, bulge_indices].every(items => items.length === points.length)) throw Error("Invalid ring fixture lengths");
  const vertices = points.map(([x, y], i) => `Vertex { point: [${literal(x)}, ${literal(y)}], bulge: ${literal(bulges[i])} }`);
  return `        (vec![${vertices.join(", ")}], ${reversed}, vec![${point_indices.join(", ")}], vec![${bulge_indices.join(", ")}]),`;
});
const generatedTests = `
#[derive(Clone, Copy)]
struct Vertex { point: [f64; 2], bulge: f64 }

${functionBlock(slab.toString("utf8"), "fn authored_ring_indices(")}

${functionBlock(warm.toString("utf8"), "pub fn reversed(")}

#[test]
fn shared_vectors_match_exact_warm_reversal() {
    let cases = [
${fixtures.join("\n")}
    ];
    for (vertices, reverse, point_indices, bulge_indices) in cases {
        let expected = if reverse { reversed(&vertices) } else { vertices.clone() };
        for (index, item) in expected.iter().enumerate() {
            let (point, bulge) = authored_ring_indices(vertices.len(), index, reverse).unwrap();
            assert_eq!(point, point_indices[index]);
            assert_eq!(bulge, bulge_indices[index]);
            assert_eq!(vertices[point].point, item.point);
            let outgoing = if reverse { -vertices[bulge].bulge } else { vertices[bulge].bulge };
            assert_eq!(outgoing.to_bits(), item.bulge.to_bits());
        }
        assert_eq!(authored_ring_indices(vertices.len(), vertices.len(), reverse), None);
    }
}

#[test]
fn extreme_lengths_do_not_overflow() {
    assert_eq!(authored_ring_indices(0, 0, true), None);
    assert_eq!(authored_ring_indices(usize::MAX, 0, true), Some((0, usize::MAX - 1)));
    assert_eq!(authored_ring_indices(usize::MAX, usize::MAX - 1, true), Some((1, 0)));
    assert_eq!(authored_ring_indices(usize::MAX, usize::MAX, true), None);
}
`;
const workspace = join(generated, "part21-values-standalone");
mkdirSync(workspace, { recursive: true });
const out = join(workspace, candidate + "-slab-ring.rs");
writeFileSync(out, generatedTests);
console.log(out);
