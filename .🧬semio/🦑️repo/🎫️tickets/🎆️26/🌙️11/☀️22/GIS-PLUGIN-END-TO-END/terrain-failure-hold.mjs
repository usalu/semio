import { open } from "node:fs/promises";

async function readMarker(path) {
  try {
    const file = await open(path, "r");
    try {
      const bytes = Buffer.alloc(4097);
      const { bytesRead } = await file.read(bytes, 0, bytes.length, 0);
      return bytesRead > 4096 ? null : bytes.toString("utf8", 0, bytesRead);
    } finally { await file.close(); }
  } catch { return null; }
}

export async function holdFailedTerrainStage({ stage, failures, origin, path, read = () => readMarker(path), now = Date.now, sleep = ms => new Promise(resolve => setTimeout(resolve, ms)) }) {
  if (!failures || !["gis3d", "gis3d-deep"].includes(stage)) return;
  const valid = async deadline => {
    try {
      const raw = await read();
      if (typeof raw !== "string" || Buffer.byteLength(raw) > 4096) return null;
      const marker = JSON.parse(raw);
      const time = now();
      if (marker === null || typeof marker !== "object" || Array.isArray(marker) || marker.origin !== origin || !Number.isSafeInteger(marker.expiresAtMs) || marker.expiresAtMs <= time || marker.expiresAtMs > time + 600000 || (deadline !== undefined && marker.expiresAtMs > deadline)) return null;
      return marker.expiresAtMs;
    } catch { return null; }
  };
  const deadline = await valid();
  if (deadline === null) return;
  console.log(JSON.stringify({ event: "terrain-failure-hold", stage, origin, expiresAtMs: deadline }));
  let remaining = 600000;
  while (remaining > 0 && await valid(deadline) !== null) {
    const interval = Math.min(1000, remaining, Math.max(1, deadline - now()));
    await sleep(interval);
    remaining -= interval;
  }
  console.log(JSON.stringify({ event: "terrain-failure-hold-released", stage, origin }));
}
