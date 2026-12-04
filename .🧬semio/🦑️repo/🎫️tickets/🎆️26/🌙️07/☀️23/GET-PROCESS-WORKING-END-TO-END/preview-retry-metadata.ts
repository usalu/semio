import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { hostWardenDirectoryV1, wardenProcessStartV1, readHostWardenGrantsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import { wardenSubjectIdV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";

export function previewRetryMetadata(url: string) {
  if (process.platform !== "darwin" && process.platform !== "linux") return null;
  try {
    const parsed = new URL(url);
    if (parsed.protocol !== "http:" || !["127.0.0.1", "localhost", "[::1]"].includes(parsed.hostname) || !parsed.port) return null;
    const listeners = () => {
      const result = spawnSync("lsof", ["-nP", `-iTCP:${parsed.port}`, "-sTCP:LISTEN", "-t"], { encoding: "utf8", timeout: 5000 });
      if (result.status !== 0) return [];
      return [...new Set(result.stdout.trim().split(/\s+/).map(Number).filter(n => Number.isSafeInteger(n) && n > 1))];
    };
    const found = listeners();
    if (found.length !== 1) return null;
    const chain: { pid: number; start: string; id: string }[] = [];
    let pid = found[0];
    for (let depth = 0; depth < 8 && pid > 1; depth++) {
      if (chain.some(row => row.pid === pid)) return null;
      const start = wardenProcessStartV1(pid);
      if (!start) return null;
      chain.push({ pid, start, id: wardenSubjectIdV1(pid, start) });
      const parent = spawnSync("ps", ["-o", "ppid=", "-p", String(pid)], { encoding: "utf8", timeout: 5000 });
      if (parent.status !== 0 || !/^\s*\d+\s*$/.test(parent.stdout)) return null;
      pid = Number(parent.stdout.trim());
    }
    if (listeners().join() !== String(found[0]) || chain.some(row => wardenProcessStartV1(row.pid) !== row.start)) return null;
    const directory = hostWardenDirectoryV1();
    const grants = readHostWardenGrantsV1(directory).filter(grant => chain.some(row => row.pid === grant.pid) && typeof grant.startMs === "number");
    const active = grants.filter(grant => {
      const row = chain.find(item => item.pid === grant.pid)!;
      const started = Date.parse(row.start);
      return Number.isFinite(started) && Math.abs(started - grant.startMs!) <= 5000;
    }).map(grant => ({ ...grant, subject: chain.find(row => row.pid === grant.pid)!.id }));
    if (listeners().join() !== String(found[0]) || chain.some(row => wardenProcessStartV1(row.pid) !== row.start)) return null;
    return { version: 1, capturedAt: new Date().toISOString(), url, endpoint: `ws://${parsed.host}/semio-stream-mux`, journal: join(directory, "alarms.jsonl"), listener: chain[0], ancestors: chain.slice(1), grants: active };

  } catch { return null; }
}
