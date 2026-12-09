/** 🧱️ TypeScript oracle of the native lane pool budget: for fixed pools it composes the TypeScript laws (`boundedPoolV1`, `poolNeedBytesV1`, `planPoolTrimV1`, `planPoolDuplicatesV1`) the way the native `plan_room` does before a lane is placed and after it ran, and dumps the lanes to remove, the shortage that refuses a new lane and the image that cannot hold the largest flavour. The refusal rule is the native one, written independently here.
 * Run: node --experimental-transform-types lanes-room-oracle.ts
 */
import { writeFileSync } from "node:fs";
import { join } from "node:path";

const framework = join(import.meta.dirname, "../../../../../../../🧰️framework");
const unit = join(framework, "🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache");
const pool = await import(join(unit, "🧵️lane/🏊️pool/🟦️.ts"));
const { UNIT_CACHE_POLICY_V1 } = await import(join(unit, "🔏️key/🟦️.ts"));
const out = join(framework, "🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🧫️fixtures/🧱️room.json");

type Lane = { id: string; claimed: boolean; lastUsedMs: number; workspace?: string; crateKey: string; bytes: number | null; owner?: string; product?: boolean; retained?: boolean; held?: boolean; recent?: boolean; flavour?: string };
const lane = (id: string, bytes: number | null, lastUsedMs: number, more: Partial<Lane> = {}): Lane => ({ id, claimed: false, lastUsedMs, crateKey: "k" + id, bytes, ...more });
const MEBI = 1048576;
const bounds = (maximumLanes: number, quotaBytes: number) => ({ maximumLanes, maximumLiveLanes: 32, quotaBytes });
type Need = { capacityBytes: number; requested: string[]; flavour?: string; wantedBytes: number; placing: boolean; volume?: [number, number] };
type Row = { name: string; lanes: Lane[]; bounds: ReturnType<typeof bounds>; need: Need };

const plan = (row: Row) => {
  const lanes: Lane[] = pool.boundedPoolV1(row.lanes), need = row.need, share = UNIT_CACHE_POLICY_V1.gc.highWaterShare;
  const high = need.volume === undefined ? Infinity : Math.floor(need.volume[0] * share), largest = pool.poolNeedBytesV1(lanes);
  const kept = (item: Lane) => item.claimed || need.requested.includes(item.id);
  const keptBytes = lanes.filter(kept).reduce((sum, item) => sum + (item.bytes ?? 0), 0), reclaimableBytes = lanes.filter((item) => !kept(item)).reduce((sum, item) => sum + (item.bytes ?? 0), 0);
  if (need.wantedBytes > 0) {
    const freeBytes = need.volume === undefined ? null : need.volume[1];
    if (keptBytes + need.wantedBytes > need.capacityBytes || (freeBytes !== null && need.wantedBytes > freeBytes + reclaimableBytes)) return { victims: [], shortage: { wantedBytes: need.wantedBytes, keptBytes, capacityBytes: need.capacityBytes, freeBytes, reclaimableBytes }, cannotHold: null };
  }
  if (largest > high) return { victims: [], shortage: null, cannotHold: { needBytes: largest, highBytes: high } };
  const pressure = need.volume !== undefined && need.volume[0] - need.volume[1] > high;
  const requested = [...need.requested, ...lanes.filter((item) => need.flavour !== undefined && item.flavour === need.flavour && item.recent === true).map((item) => item.id)];
  const widened = { ...row.bounds, maximumLanes: Math.max(0, row.bounds.maximumLanes - (need.placing ? 1 : 0)), quotaBytes: Math.max(0, Math.max(row.bounds.quotaBytes, largest) - need.wantedBytes) };
  return { victims: pool.planPoolTrimV1(lanes, widened, { requested, pressure }), shortage: null, cannotHold: null };
};

const idle = (count: number, bytes: number) => Array.from({ length: count }, (_, index) => lane("i" + index, bytes, 1000 + index * 10));
const rows: Row[] = [
  { name: "a pool inside its bounds makes room by removing nothing", lanes: idle(3, 1000), bounds: bounds(16, 10 * MEBI), need: { capacityBytes: 100 * MEBI, requested: [], wantedBytes: 1000, placing: true } },
  { name: "the new lane would pass the byte quota: the least recently used idle lane goes first", lanes: idle(3, 1000), bounds: bounds(16, 3500), need: { capacityBytes: 100000, requested: [], wantedBytes: 1000, placing: true } },
  { name: "a quota below what the new lane needs removes every idle lane", lanes: idle(3, 1000), bounds: bounds(16, 1500), need: { capacityBytes: 100000, requested: [], wantedBytes: 1000, placing: true } },
  { name: "a full count bound removes one idle lane for the new lane", lanes: idle(16, 10), bounds: bounds(16, 10 * MEBI), need: { capacityBytes: 100 * MEBI, requested: [], wantedBytes: 0, placing: true } },
  { name: "after a run the pool is trimmed to its bound without making room for a new lane", lanes: idle(18, 10), bounds: bounds(16, 10 * MEBI), need: { capacityBytes: 100 * MEBI, requested: ["i17"], wantedBytes: 0, placing: false } },
  { name: "a running lane is never removed and counts against the quota", lanes: [lane("run", 2000, 1, { claimed: true }), ...idle(2, 1000)], bounds: bounds(16, 3500), need: { capacityBytes: 100000, requested: [], wantedBytes: 1000, placing: true } },
  { name: "a requested lane is never removed", lanes: idle(4, 1000), bounds: bounds(16, 3500), need: { capacityBytes: 100000, requested: ["i0"], wantedBytes: 1000, placing: true } },
  { name: "a retained product lane is neither counted nor removed", lanes: [lane("qret", 9000, 1, { product: true, retained: true }), ...idle(2, 1000)], bounds: bounds(16, 3500), need: { capacityBytes: 100000, requested: [], wantedBytes: 1000, placing: true } },
  { name: "idle copies of one lane go whatever the bounds say", lanes: [lane("a", 100, 10, { owner: "s|a", crateKey: "same", flavour: "f" }), lane("b", 100, 20, { owner: "s|a", crateKey: "same", flavour: "f" }), lane("c", 100, 30, { owner: "s|a", crateKey: "same", flavour: "f" })], bounds: bounds(16, 10 * MEBI), need: { capacityBytes: 100 * MEBI, requested: [], flavour: "f", wantedBytes: 0, placing: false } },
  { name: "recent lanes of the flavour stay while the volume has room", lanes: [lane("r1", 400, 100, { recent: true, flavour: "f" }), lane("r2", 400, 200, { recent: true, flavour: "f" }), lane("o1", 100, 50)], bounds: bounds(16, 600), need: { capacityBytes: 100000, requested: [], flavour: "f", wantedBytes: 0, placing: false, volume: [100000, 90000] } },
  { name: "recent lanes of the flavour go under free-space pressure", lanes: [lane("r1", 400, 100, { recent: true, flavour: "f" }), lane("r2", 400, 200, { recent: true, flavour: "g" }), lane("o1", 100, 50)], bounds: bounds(16, 300), need: { capacityBytes: 100000, requested: [], flavour: "f", wantedBytes: 0, placing: false, volume: [1000, 50] } },
  { name: "running lanes that keep most of the image refuse a new lane and remove nothing", lanes: [lane("run", 3000, 1, { claimed: true }), ...idle(2, 1000)], bounds: bounds(16, 100000), need: { capacityBytes: 5000, requested: [], wantedBytes: 3000, placing: true } },
  { name: "a volume without room for the lane even after every idle lane goes refuses it", lanes: idle(2, 1000), bounds: bounds(16, 100000), need: { capacityBytes: 100000, requested: [], wantedBytes: 5000, placing: true, volume: [1000000, 1000] } },
  { name: "a volume whose idle lanes would free enough does not refuse", lanes: idle(2, 1000), bounds: bounds(16, 3500), need: { capacityBytes: 100000, requested: [], wantedBytes: 1500, placing: true, volume: [1000000, 600] } },
  { name: "an image that cannot hold the largest flavour below its high-water mark removes nothing", lanes: [lane("a", 900, 10, { flavour: "f" }), lane("b", 10, 20)], bounds: bounds(1, 10), need: { capacityBytes: 100000, requested: [], flavour: "f", wantedBytes: 0, placing: false, volume: [1000, 500] } },
];
const expected = [{ name: "the largest size of the lanes of the flavour", lanes: [lane("a", 10, 1, { flavour: "f" }), lane("b", 30, 2, { flavour: "f" }), lane("c", 99, 3, { flavour: "g" }), lane("d", 50, 4)], flavour: "f", expect: 30 }, { name: "no lane of the flavour", lanes: [lane("a", 10, 1, { flavour: "f" })], flavour: "g", expect: 0 }, { name: "lanes without a flavour for a build without one", lanes: [lane("a", 10, 1, { flavour: "f" }), lane("d", 50, 4), lane("e", null, 5)], flavour: undefined, expect: 50 }].map((row) => ({ ...row, expect: Math.max(0, ...row.lanes.filter((item) => item.flavour === row.flavour).map((item) => item.bytes ?? 0)) }));
writeFileSync(out, JSON.stringify({ version: 1, description: "Pool budget vectors: the room the pool makes before a lane is placed and after it ran (`plan_room`), from the TypeScript pool laws (`lanes-room-oracle.ts` of the REPO-RUST-CONTROL-PLANE-END-TO-END ticket); the refusal rule is the native one.", room: rows.map((row) => ({ ...row, expect: plan(row) })), expected }, null, 1) + "\n");
console.log(rows.length);
