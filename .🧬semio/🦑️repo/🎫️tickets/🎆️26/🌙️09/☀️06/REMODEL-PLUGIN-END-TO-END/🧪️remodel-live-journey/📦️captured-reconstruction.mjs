/** 📦️ Identifies the project and build captured by the reconstruction journey. */
import { createHash } from "node:crypto";
import { createReadStream, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = resolve(dirname(fileURLToPath(import.meta.url)), "..");
export const archive = join(ticket, "🗑️generated/release-1226/fresh-reconstruction-8fee71-ack-1139/remodeling-20261227T115143Z.semio-archive");
const expectedHash = "2385f0cd2c61548262012fd8823ee26137164fd9af0fc9603a72af3ab5c13f9e";
export const expectedCore = "d31ee5767553d4cd900ae257cf53bb448622d26b1c88b30a0d88e7cf834a5919";
export const expected = "RESULTS Mesh: Reconstructed, 102051 vertices, 159296 triangles Sparse point cloud: 1193 Dense point cloud: 67870 Trajectory: 36 poses Geo products: none Frames Play Picture Window Options Actions Utilities Model";
export const assert = (condition, message) => { if (!condition) throw new Error(message); };
export async function verifyArchive() {
  const stat = statSync(archive), hash = createHash("sha256");
  for await (const chunk of createReadStream(archive)) hash.update(chunk);
  assert(stat.size === 8154128 && hash.digest("hex") === expectedHash, "captured archive identity changed");
  return { bytes: stat.size, sha256: expectedHash };
}
export const documentId = "01a2b74e-c8a7-7cb6-ac70-7c78828c7327";
