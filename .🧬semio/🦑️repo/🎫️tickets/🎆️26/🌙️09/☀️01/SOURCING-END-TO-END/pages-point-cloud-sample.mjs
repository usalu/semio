import { createHash } from "node:crypto";

/** ☁️ Creates a cyan point sample that differs from the magenta mesh placement fixture. */
export function pointCloudPlacementFixture() {
  const vertices = [];
  for (let z = 0; z < 32; z++) {
    for (let x = 0; x < 32; x++) {
      if (x >= 24 && z >= 24) continue;
      vertices.push(`${(x - 15.5) / 8} 0 ${z / 8} 0 255 255`);
    }
  }
  const bytes = Buffer.from([
    "ply", "format ascii 1.0", `element vertex ${vertices.length}`,
    "property float x", "property float y", "property float z",
    "property uchar red", "property uchar green", "property uchar blue",
    "end_header", ...vertices, "",
  ].join("\n"));
  return {
    name: "placement-points.ply",
    mediaType: "application/vnd.ply",
    bytes,
    pointCount: vertices.length,
    sha256: createHash("sha256").update(bytes).digest("hex"),
  };
}
