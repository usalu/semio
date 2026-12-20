/** 🧊️ Verifies the box-fillet geometry delivered to a mounted World3dHost. */
import type { MatrixPageV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import example from "../../../../../../../🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/📐️box-fillet-preview/🧪️tests/🧫️fixtures/🧩️example/🔣️.json";

type RecordValue = Record<string, unknown>;
const record = (value: unknown): RecordValue | undefined => value !== null && typeof value === "object" && !Array.isArray(value) ? value as RecordValue : undefined;

/** 📐️ Requires a referenced solid mesh with finite indexed triangles and the authored box bounds. */
export function assertBoxFilletScene(value: unknown): void {
  const scene = record(value);
  if (!Array.isArray(scene?.meshes) || !Array.isArray(scene.instances)) throw Error("world scene has no mesh and instance arrays");
  const instanceId = `${example.preview.node}@${example.preview.channel}#0`;
  const instance = scene.instances.map(record).find(row => row?.id === instanceId);
  const mesh = scene.meshes.map(record).find(row => row?.id === instance?.meshId);
  const data = record(mesh?.data);
  if (!instance || !mesh || mesh.role !== "solid" || !Array.isArray(data?.positions) || !Array.isArray(data.indices)) throw Error(`world scene has no referenced ${instanceId} solid`);
  const positions = data.positions;
  const indices = data.indices;
  if (positions.length < 9 || positions.length % 3 !== 0 || !positions.every(value => typeof value === "number" && Number.isFinite(value))) throw Error("box-fillet positions are invalid");
  if (indices.length < example.delivery.minTriangles * 3 || indices.length % 3 !== 0 || !indices.every(value => Number.isInteger(value) && value >= 0 && value < positions.length / 3)) throw Error("box-fillet triangle indices are invalid or incomplete");
  const minimum = [Infinity, Infinity, Infinity];
  const maximum = [-Infinity, -Infinity, -Infinity];
  for (let i = 0; i < positions.length; i++) {
    const axis = i % 3;
    minimum[axis] = Math.min(minimum[axis]!, positions[i] as number);
    maximum[axis] = Math.max(maximum[axis]!, positions[i] as number);
  }
  if (minimum.some((value, axis) => Math.abs(value - example.delivery.boundingBoxMin[axis]!) > example.delivery.boundingBoxTolerance) || maximum.some((value, axis) => Math.abs(value - example.delivery.boundingBoxMax[axis]!) > example.delivery.boundingBoxTolerance)) throw Error("box-fillet bounds do not match the authored example");
  const nondegenerate = indices.some((_, offset) => {
    if (offset % 3 !== 0) return false;
    const [a, b, c] = indices.slice(offset, offset + 3).map(index => (index as number) * 3);
    const u = [0, 1, 2].map(axis => (positions[b! + axis] as number) - (positions[a! + axis] as number));
    const v = [0, 1, 2].map(axis => (positions[c! + axis] as number) - (positions[a! + axis] as number));
    return Math.hypot(u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!) > 1e-12;
  });
  if (!nondegenerate) throw Error("box-fillet triangles are degenerate");
}

/** 🔎️ Reads mounted host data; the matrix runner retries until a matching scene arrives. */
export async function verifyBoxFilletScene(page: MatrixPageV1, signal: AbortSignal): Promise<void> {
  signal.throwIfAborted();
  const hosts = await page.probe<{ meshes: string | null; instances: string | null }[]>(`Array.from(document.querySelectorAll('.semio-world-3d-host[data-meshes-json][data-instances-json]')).filter(host => host.getClientRects().length > 0 && getComputedStyle(host).visibility !== 'hidden').map(host => ({meshes: host.getAttribute('data-meshes-json'), instances: host.getAttribute('data-instances-json')}))`);
  signal.throwIfAborted();
  let failure: unknown = new Error("no mounted world host carries the box-fillet scene");
  for (const host of hosts) {
    try { assertBoxFilletScene({ meshes: JSON.parse(host.meshes ?? "null"), instances: JSON.parse(host.instances ?? "null") }); return; }
    catch (error) { failure = error; }
  }
  throw failure;
}
