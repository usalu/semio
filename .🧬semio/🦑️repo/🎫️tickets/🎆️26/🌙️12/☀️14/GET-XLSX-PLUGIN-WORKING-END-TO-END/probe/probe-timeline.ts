/** 🔬️ One timeline of one open, in milliseconds from the choice of the file: activations and their replies, every message to the document's actor with its
 * events or command and size, the replies, the grid and the settled document. Usage: `bun probe-timeline.ts rows` (10 columns). */
import { join } from "node:path";
import { editorId, inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

const rows = Number(process.argv[2]);

function spy(): void {
  type Entry = { at: number; way: string; text: string };
  const log: Entry[] = [];
  (window as unknown as { __timeline: Entry[] }).__timeline = log;
  const requests = new Map<unknown, string>();
  const describe = (data: Record<string, unknown>): string => {
    const size = (value: unknown, depth = 0): number => ArrayBuffer.isView(value) || value instanceof ArrayBuffer ? value.byteLength : value && typeof value === "object" && depth < 6 ? Object.values(value).reduce<number>((sum, item) => sum + size(item, depth + 1), 0) : 0;
    const names = (value: unknown, depth = 0, found = new Set<string>()): Set<string> => {
      if (value && typeof value === "object" && !ArrayBuffer.isView(value) && depth < 5 && found.size < 12)
        for (const [key, item] of Object.entries(value)) {
          if (/^(kind|type|command|action|capability|job|tag)$/u.test(key) && typeof item === "string" && item.length < 60) found.add(`${key}=${item}`);
          names(item, depth + 1, found);
        }
      return found;
    };
    return `${String(data.kind ?? data.type ?? "?")} req=${String(data.requestId ?? "")} ${[...names(data)].join(",")} ${size(data)}B`;
  };
  const actor = (data: Record<string, unknown>) => String(data.actorId ?? requests.get(data.requestId) ?? "");
  const native = Worker.prototype.postMessage;
  Worker.prototype.postMessage = function (this: Worker & { __heard?: boolean }, ...args: unknown[]) {
    if (!this.__heard) {
      this.__heard = true;
      this.addEventListener("message", (event) => {
        const data = event.data as Record<string, unknown> | null;
        if (data && actor(data).startsWith("stdio-office#2")) log.push({ at: performance.now(), way: "reply", text: describe(data) });
      });
    }
    const data = args[0] as Record<string, unknown> | null;
    if (data && actor(data).startsWith("stdio-office#2")) {
      requests.set(data.requestId, actor(data));
      log.push({ at: performance.now(), way: "post", text: describe(data) });
    }
    (native as (...values: unknown[]) => void).apply(this, args);
  };
}

await inBrowser(async (j) => {
  await j.page.addInitScript(spy);
  await j.s.boot();
  const bytes = workbook([{ name: "Data", cells: rowCells(Array.from({ length: rows }, (_, row) => Array.from({ length: 10 }, (_, column) => row * 10 + column))) }]);
  const opened = await j.s.openViaPicker(bytes, "Time.xlsx", 1, editorId);
  await j.grid("Data").waitFor({ timeout: 120_000 });
  const chosen = (await j.page.evaluate(() => performance.now())) - (performance.now() - opened.chosenAt);
  console.log(`[probe] ${Math.round(performance.now() - opened.chosenAt)} ms grid visible (polled)`);
  await j.page.waitForTimeout(12_000);
  const log = await j.page.evaluate(() => (window as unknown as { __timeline: { at: number; way: string; text: string }[] }).__timeline);
  const groups = new Map<string, { first: number; last: number; count: number; bytes: number }>();
  for (const entry of log) {
    if (entry.text.startsWith("original-turn-receipt")) continue;
    const key = `${entry.way} ${entry.text.replace(/req=\S*/u, "").replace(/ \d+B$/u, "")}`;
    const size = Number(/ (\d+)B$/u.exec(entry.text)?.[1] ?? 0);
    const held = groups.get(key);
    if (held) Object.assign(held, { last: entry.at, count: held.count + 1, bytes: held.bytes + size });
    else groups.set(key, { first: entry.at, last: entry.at, count: 1, bytes: size });
  }
  console.log(`[probe] ${log.length} messages with stdio-office#2, by shape: first..last ms, count, bytes`);
  for (const [key, group] of [...groups].sort((a, b) => a[1].first - b[1].first)) console.log(`[probe] ${Math.round(group.first - chosen)}..${Math.round(group.last - chosen)} ms x${group.count} ${group.bytes}B ${key.slice(0, 260)}`);
})("en", "timeline", join(import.meta.dir, "../🗑️generated/pane/timeline")).catch((error) => console.log(`[probe] stopped: ${String(error).slice(0, 300)}`));
