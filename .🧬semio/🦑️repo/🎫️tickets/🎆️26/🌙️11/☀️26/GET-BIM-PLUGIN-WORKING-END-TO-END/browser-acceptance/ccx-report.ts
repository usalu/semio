/** 📋️ The one table of `ccx-measure.ts`, from the two raw files of `targets.ts` and the 1223e figures; pure. */
import { countEdit, parseRun, type Row } from "./ccx-trace.ts";
import { spread } from "./targets-statistics.ts";

export type Load = { loadAverage: number[] | null };
export type Sample = { name: string; index: number; ms: number | null; valid: boolean; detail: Record<string, any>; before: Load; after: Load };
export type Raw = { url?: string; measured?: any; notes?: string[]; cancelled?: boolean; samples: Sample[] };
export type Baseline = { component: string; note: string; times: Record<string, { median: string; load: string }> };

const MEASURES = [["open.cold.usable", "Open until the plan", "< 3 s"], ["open.cold.complete", "Open until complete", "< 10 s"], ["tool.key", "Tool key", "< 100 ms"], ["wall.draw", "Wall edit until drawn", "< 200 ms"], ["wall.first", "Wall edit, first change", "none"]] as const;

const time = (ms: number) => (ms >= 1000 ? `${(ms / 1000).toFixed(2)} s` : `${Math.round(ms)} ms`);
const middle = (values: number[], show: (value: number) => string) => { const found = spread(values); return found.median === null ? "not measured" : `${show(found.median)} (${show(found.q1!)} to ${show(found.q3!)})`; };
const loads = (samples: Sample[]) => { const found = spread(samples.flatMap((sample) => [sample.before, sample.after]).flatMap((load) => load.loadAverage?.[0] ?? [])); return found.median === null ? "not read" : `${found.min!.toFixed(1)} to ${found.max!.toFixed(1)}, median ${found.median.toFixed(1)}`; };
const drawn = (raw: Raw) => raw.samples.filter((sample) => sample.name === "wall.draw");
const timed = (raw: Raw, name: string): { sample: Sample; ms: number }[] => raw.samples.flatMap((sample) => {
  if (name === "wall.draw" || name === "wall.first") {
    const ms = name === "wall.draw" ? sample.ms : sample.detail.firstChangeMs;
    return sample.name === "wall.draw" && sample.detail.drawn && ms != null ? [{ sample, ms }] : [];
  }
  return sample.name === name && sample.valid && sample.ms !== null ? [{ sample, ms: sample.ms }] : [];
});
const count = (value: number) => String(Math.round(value * 10) / 10);
const kinds = (record: Readonly<Record<string, number>>) => Object.entries(record).map(([name, value]) => `${name} ${value}`).join(", ") || "none";
const load1 = (sample: Sample) => sample.after.loadAverage?.[0]?.toFixed(1) ?? "n/a";

export function report(times: Raw, counters: Raw, baseline: Baseline): string {
  const lines = [`# 📏️ Family House against ${baseline.component}`, "", `Site: ${times.url ?? counters.url ?? "?"}. Component: ${(times.measured?.components ?? counters.measured?.components ?? []).map((part: any) => `${part.path.split("/").pop()} ${String(part.sha256).slice(0, 12)}`).join(", ") || "not identified"}. ${baseline.note}`, "", "Times: pass 1, runtime diagnostics OFF. Counters: pass 2, diagnostics ON (its times are skewed and not compared). Median (quartiles); load is the 1 minute average.", "", `| Measure | ${baseline.component} | load | now | n | load | target |`, "| --- | --- | --- | --- | --- | --- | --- |"];
  for (const [name, label, target] of MEASURES) {
    const found = timed(times, name), old = baseline.times[name];
    lines.push(`| ${label} | ${old?.median ?? "not measured"} | ${old?.load ?? "n/a"} | ${middle(found.map((row) => row.ms), time)} | ${found.length} | ${loads(found.map((row) => row.sample))} | ${target} |`);
  }
  const edits = drawn(counters).map((sample) => ({ sample, row: countEdit(sample.detail.trace ?? []) }));
  const traced = edits.filter((edit) => edit.row.seen);
  const counter = (label: string, read: (row: Row) => number) => lines.push(`| ${label} per wall edit (diagnostics ON) | no counters | n/a | ${traced.length ? middle(traced.map((edit) => read(edit.row)), count) : "no trace lines seen"} | ${traced.length} | ${loads(traced.map((edit) => edit.sample))} | none |`);
  counter("UI refreshes (derived, lower bound)", (row) => row.refreshes);
  counter("BIM body renders", (row) => row.renders);
  counter("Inference runs", (row) => row.runs);
  counter("Inference probes", (row) => row.probes);
  counter("Nodes computed", (row) => row.computed);
  counter("Nodes computed after the first refresh", (row) => row.computedAfterFirstRefresh);
  counter("Inference step ms", (row) => row.stepUs / 1000);
  counter("Node compute ms", (row) => row.computeUs / 1000);
  lines.push("", "## ⚠️ Cases that do not compare or were not measured", "");
  for (const [label, raw] of [["Pass 1 (times)", times], ["Pass 2 (counters)", counters]] as const) {
    const walls = drawn(raw), failed = walls.filter((sample) => raw.samples.find((other) => other.name === "wall.delete" && other.index === sample.index)?.valid !== true);
    lines.push(`- ${label}: ${walls.length} walls attempted, ${walls.filter((sample) => sample.detail.drawn).length} drawn, delete check failed on ${failed.length}${failed.length ? ` (samples ${failed.map((sample) => sample.index).join(", ")})` : ""}. \`targets.ts\` marks those wall samples invalid; the times above count every drawn wall, as the ${baseline.component} figure does.`);
    if (walls.length && failed.length < walls.length) lines.push(`- ${label}: ${walls.length - failed.length} walls were deleted again, so the model did not grow by them; in ${baseline.component} all 20 stayed.`);
    for (const note of raw.notes ?? []) lines.push(`- ${label}: ${note.replace(/\s+/gu, " ")}`);
    if (raw.cancelled) lines.push(`- ${label}: cancelled, partial.`);
  }
  const armed = times.samples.reduce((sum, sample) => sum + (sample.detail.trace?.length ?? 0), 0);
  if (armed) lines.push(`- Pass 1 printed ${armed} trace lines although its switch is off: the served build arms diagnostics, so the times are skewed.`);
  const unparsed = edits.reduce((sum, edit) => sum + edit.row.unparsed, 0);
  if (unparsed) lines.push(`- ${unparsed} run lines could not be parsed and are in no number.`);
  lines.push("", "## 🧱️ Every wall edit (pass 2, diagnostics ON)", "", "| wall | load | drawn after, skewed | refreshes | body renders (BIM, framework) | runs | probes | outcomes | sessions | stamps | computed (after 1st refresh) | by kind | carried | confirmed |", "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
  for (const { sample, row } of edits) lines.push(row.seen ? `| ${sample.index} | ${load1(sample)} | ${sample.ms === null ? "no result" : time(sample.ms)} | ${row.refreshes} | ${row.renders}, ${row.frameworkRenders} | ${row.runs} | ${row.probes} | ${kinds(row.outcomes)} | ${row.sessions.join(", ")} | ${row.stamps} | ${row.computed} (${row.computedAfterFirstRefresh}) | ${kinds(row.computedByKind)} | ${row.carried} | ${row.confirmed} |` : `| ${sample.index} | ${load1(sample)} | ${sample.ms === null ? "no result" : time(sample.ms)} | no trace lines seen |||||||||||`);
  lines.push("", "## 🔬️ Every run (what `../second-refresh-1224.md` decides on)", "", "| wall | render | session | outcome | stamp | snapshot | demand | fuel | steps | gated | held | changed | stale | compared | computed | carried | confirmed |", "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
  for (const { sample } of edits) for (const line of (sample.detail.trace ?? []) as string[]) {
    const run = parseRun(line);
    if (run) lines.push(`| ${sample.index} | ${run.render} | ${run.session} | ${run.outcome} | ${run.stamp} | ${run.snapshot ?? "n/a"} | ${run.demand.replaceAll("|", "/")} | ${run.fuel} | ${run.steps} | ${run.gated} | ${run.held} | ${run.changed} | ${run.stale} | ${run.compared} | ${kinds(run.computedByKind)} | ${run.carried ?? "n/a"} | ${run.confirmed ?? "n/a"} |`);
  }
  return `${lines.join("\n")}\n`;
}
