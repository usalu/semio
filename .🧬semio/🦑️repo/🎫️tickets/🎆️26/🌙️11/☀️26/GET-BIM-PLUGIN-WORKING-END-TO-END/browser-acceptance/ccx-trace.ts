/** 🧮️ The `[TRACE] bim-run`, `bim-render` and `count ui.render` lines of one wall edit as one row of counters; no browser, no clock. The line format is that of `../run-counters-1224-ccx-reviewed.patch`. */
export type Run = Readonly<{ render: number; session: string; outcome: string; stamp: string; demand: string; fuel: number; steps: number; gated: boolean; held: boolean; changed: boolean; stale: boolean; compared: number; computedByKind: Readonly<Record<string, number>>; foreign: number; stepUs: number; computeUs: number; carried: number | null; confirmed: number | null; snapshot: string | null }>;
export type Row = Readonly<{ seen: boolean; refreshes: number; renders: number; frameworkRenders: number; runs: number; probes: number; outcomes: Readonly<Record<string, number>>; sessions: readonly string[]; stamps: number; computed: number; computedAfterFirstRefresh: number; computedByKind: Readonly<Record<string, number>>; carried: number; confirmed: number; stepUs: number; computeUs: number; unparsed: number }>;

const RUN = /\[TRACE\] bim-run render=(\d+) session=(.*?) outcome=(\S+) stamp=(\S+) demand=(.*?) fuel=(\d+) steps=(\d+) gated=(true|false) held=(true|false) changed=(true|false) stale=(true|false) compared=(\d+) computed_by_kind=(\{.*?\}) foreign=(\d+) diff_us=\d+ prepare_us=\d+ plan_us=\d+ step_us=(\d+) compute_us=(\d+)(.*)$/u;
const RENDER = /\[TRACE\] bim-render render=\d+ body=(\S+)/u;
const FRAMEWORK_RENDER = /\[TRACE\] count ui\.render \S+/u;

/** 🔎️ One run line, `null` when the line is not a whole one. */
export function parseRun(line: string): Run | null {
  const found = RUN.exec(line.trimEnd());
  if (!found) return null;
  const [, render, session, outcome, stamp, demand, fuel, steps, gated, held, changed, stale, compared, computed, foreign, step, compute, tail] = found as unknown as string[];
  const field = (name: string) => new RegExp(`(?:^| )${name}=(\\S+)`, "u").exec(tail!)?.[1] ?? null;
  const number = (name: string) => (field(name) === null ? null : Number(field(name)));
  return { render: Number(render), session: session!, outcome: outcome!, stamp: stamp!, demand: demand!, fuel: Number(fuel), steps: Number(steps), gated: gated === "true", held: held === "true", changed: changed === "true", stale: stale === "true", compared: Number(compared), computedByKind: JSON.parse(computed!), foreign: Number(foreign), stepUs: Number(step), computeUs: Number(compute), carried: number("carried"), confirmed: number("confirmed"), snapshot: field("snapshot") };
}

/** 🧾️ The counters of the lines of one edit, in the order they were printed. A UI refresh is derived, not printed: a body rendered again starts the next one, so `refreshes` is a lower bound. */
export function countEdit(lines: readonly string[]): Row {
  const outcomes: Record<string, number> = {}, byKind: Record<string, number> = {};
  const sessions = new Set<string>(), stamps = new Set<string>();
  let bodies = new Set<string>();
  const row = { refreshes: 0, renders: 0, frameworkRenders: 0, runs: 0, probes: 0, computed: 0, computedAfterFirstRefresh: 0, carried: 0, confirmed: 0, stepUs: 0, computeUs: 0, unparsed: 0 };
  for (const line of lines) {
    const body = RENDER.exec(line)?.[1];
    if (body !== undefined) {
      row.renders += 1;
      if (!row.refreshes || bodies.has(body)) { row.refreshes += 1; bodies = new Set(); }
      bodies.add(body);
    } else if (FRAMEWORK_RENDER.test(line)) row.frameworkRenders += 1;
    else if (line.includes("[TRACE] bim-run ")) {
      const run = parseRun(line);
      if (!run) { row.unparsed += 1; continue; }
      if (run.outcome === "probe") row.probes += 1; else row.runs += 1;
      outcomes[run.outcome] = (outcomes[run.outcome] ?? 0) + 1;
      sessions.add(run.session);
      if (run.stamp !== "none") stamps.add(run.stamp);
      for (const [kind, count] of Object.entries(run.computedByKind)) {
        byKind[kind] = (byKind[kind] ?? 0) + count;
        row.computed += count;
        if (row.refreshes > 1) row.computedAfterFirstRefresh += count;
      }
      row.carried += run.carried ?? 0;
      row.confirmed += run.confirmed ?? 0;
      row.stepUs += run.stepUs;
      row.computeUs += run.computeUs;
    }
  }
  return { seen: row.renders + row.frameworkRenders + row.runs + row.probes + row.unparsed > 0, ...row, outcomes, sessions: [...sessions].sort(), stamps: stamps.size, computedByKind: byKind };
}
