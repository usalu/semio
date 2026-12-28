import type { MatrixPageV1, MatrixVerifierV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";

type Span = Readonly<{ stage: string; start: number; duration: number; detail: Readonly<Record<string, string | number | boolean | null>> }>;
type Read = Readonly<{ now: number; mark: number; spans: readonly Span[] }>;

const QUIET_MS = 2000;
const PATIENCE_MS = 3800;
const POLL_MS = 100;
const ARM = `(()=>{localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS_HOP_TRACE","1");globalThis.dispatchEvent(new Event("semio-runtime-diagnostics-changed"));const held=window.__semioSpeedV1??={spans:[],observer:null,mark:0};if(held.observer===null){held.observer=new PerformanceObserver(list=>{for(const entry of list.getEntries())if(entry.name.startsWith("semio.hop."))held.spans.push({stage:entry.name.slice(10),start:entry.startTime,duration:entry.duration,detail:entry.detail??{}});});held.observer.observe({type:"measure"});}held.spans.length=0;held.mark=performance.now();return true;})()`;
const READ = `(()=>{const held=window.__semioSpeedV1;return{now:performance.now(),mark:held.mark,spans:held.spans.filter(span=>span.start>=held.mark)};})()`;

const end = (span: Span): number => span.start + span.duration;
const requests = (span: Span): boolean => String(span.detail.eventKinds ?? "").includes("request");
const working = (span: Span): boolean => ["invoke", "arm", "mesh.decode", "refresh.apply"].includes(span.stage) || (span.stage === "worker.guest" && (Number(span.detail.drivePolls ?? 0) > 0 || requests(span)));
const lastWork = (read: Read): number => read.spans.filter(working).reduce((latest, span) => Math.max(latest, end(span)), read.mark);
const settled = (read: Read): boolean => read.spans.some(span => span.stage === "mesh.decode") && read.now - lastWork(read) >= QUIET_MS;

async function waitSettled(page: MatrixPageV1, signal: AbortSignal): Promise<Read> {
  const until = performance.now() + PATIENCE_MS;
  for (;;) {
    const read = await page.probe<Read>(READ);
    if (settled(read) || performance.now() >= until) return read;
    signal.throwIfAborted();
    await new Promise<void>(resolve => setTimeout(resolve, POLL_MS));
  }
}

function covered(spans: readonly Span[]): number {
  let total = 0, reached = 0;
  for (const span of [...spans].sort((left, right) => left.start - right.start)) {
    total += Math.max(0, end(span) - Math.max(reached, span.start));
    reached = Math.max(reached, end(span));
  }
  return total;
}

function table(read: Read): string {
  const extensions = new Set(read.spans.filter(span => span.stage === "worker.guest" && requests(span)).map(span => span.detail.actorId));
  const rows = new Map<string, { count: number; totalMs: number; maxMs: number; turns: number; bytes: number }>();
  for (const span of read.spans) {
    const actor = span.stage.startsWith("worker.") ? (extensions.has(span.detail.actorId) ? "/extension" : "/app") : "";
    const key = span.stage + actor + (span.stage === "invoke" || span.stage === "arm" ? "/" + String(span.detail.actionId ?? span.detail.action) : "");
    const row = rows.get(key) ?? { count: 0, totalMs: 0, maxMs: 0, turns: 0, bytes: 0 };
    row.count += 1;
    row.totalMs += span.duration;
    row.maxMs = Math.max(row.maxMs, span.duration);
    if (span.stage === "worker.guest") row.turns += 1 + Number(span.detail.drivePolls ?? 0);
    if (span.stage === "worker.guest") row.bytes += Number(span.detail.commandPageBytes ?? 0);
    rows.set(key, row);
  }
  const lastMesh = read.spans.filter(span => span.stage === "mesh.decode").reduce((latest, span) => Math.max(latest, end(span)), read.mark);
  const wall = lastWork(read) - read.mark;
  const invocations = read.spans.filter(span => span.stage === "worker.guest" && requests(span)).length;
  return [
    `settled / eingeschwungen: ${settled(read)}`,
    `last mesh / letztes Netz: ${Math.round(lastMesh - read.mark)} ms`,
    `wall / Gesamtdauer: ${Math.round(wall)} ms`,
    `outside every span / außerhalb aller Spannen: ${Math.round(Math.max(0, wall - covered(read.spans)))} ms`,
    `extension requests / Erweiterungsanfragen: ${invocations}`,
    "stage\tcount\ttotalMs\tmaxMs\tturns\tmsPerTurn\tcommandPageBytes",
    ...[...rows].sort((left, right) => right[1].totalMs - left[1].totalMs).map(([stage, row]) => [stage, row.count, row.totalMs.toFixed(1), row.maxMs.toFixed(1), row.turns, row.turns === 0 ? "" : (row.totalMs / row.turns).toFixed(3), row.bytes].join("\t")),
  ].join("\n");
}

export const speedVerifiersV1: Readonly<Record<string, MatrixVerifierV1>> = {
  "speed-arm": async page => { await page.probe(ARM); },
  "speed-wait": async (page, signal) => { await waitSettled(page, signal); },
  "speed-report": async (page, signal) => { process.stderr.write(table(await waitSettled(page, signal)) + "\n"); },
};
