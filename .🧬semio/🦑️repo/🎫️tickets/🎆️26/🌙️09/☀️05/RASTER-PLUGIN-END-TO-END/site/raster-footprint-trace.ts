import { appendFileSync, mkdirSync } from "node:fs";
import { systemDarwinFootprintPortV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🍏️native-footprint/🟦️.ts";

type ProcessRow = { pid: number; parent: number; rss: number; kind: string };

/** 📏️ Samples the same per-PID metric as the warden without holding browser resources. */
export function traceRasterFootprintV1(rootPid = process.pid): () => void {
  const meter = systemDarwinFootprintPortV1();
  if (!meter) return () => undefined;
  const generated = new URL("../🗑️generated/", import.meta.url);
  mkdirSync(generated, { recursive: true });
  const sink = new URL(`raster-footprint-${rootPid}.jsonl`, generated);
  console.log("Tracing per-process browser footprint in", sink.pathname);
  const poll = () => {
    const scan = Bun.spawnSync(["ps", "-ax", "-o", "pid=", "-o", "ppid=", "-o", "rss=", "-o", "command="]);
    if (scan.exitCode !== 0) return true;
    const children = new Map<number, ProcessRow[]>();
    let root: ProcessRow | undefined;
    for (const line of scan.stdout.toString().split("\n")) {
      const row = /^\s*(\d+)\s+(\d+)\s+(\d+)\s+(.+)$/u.exec(line);
      if (!row) continue;
      const pid = Number(row[1]), parent = Number(row[2]), command = row[4]!;
      const kind = pid === rootPid ? "runner" : /--type=([^\s]+)/u.exec(command)?.[1] ?? (/chrome-headless-shell|Google Chrome/u.test(command) ? "browser" : "helper");
      const entry = { pid, parent, rss: Number(row[3]) * 1024, kind };
      if (pid === rootPid) root = entry;
      const siblings = children.get(parent) ?? [];
      siblings.push(entry);
      children.set(parent, siblings);
    }
    if (!root) return false;
    const queue = [root];
    for (const entry of queue) queue.push(...(children.get(entry.pid) ?? []));
    const processes = queue.map(entry => ({ ...entry, footprint: meter.footprint(entry.pid) }));
    appendFileSync(sink, JSON.stringify({ at: Date.now(), processes }) + "\n");
    return true;
  };
  if (!poll()) return () => undefined;
  const interval = setInterval(() => { if (!poll()) clearInterval(interval); }, 750);
  return () => {
    clearInterval(interval);
    poll();
  };
}

if (import.meta.main) {
  const rootPid = Number(process.argv[2]);
  if (!Number.isSafeInteger(rootPid) || rootPid <= 1) throw new RangeError("Expected the process ID of the browser runner");
  traceRasterFootprintV1(rootPid);
}
