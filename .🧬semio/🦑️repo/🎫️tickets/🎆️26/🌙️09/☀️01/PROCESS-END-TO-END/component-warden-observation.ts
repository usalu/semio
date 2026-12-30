import { resolve } from "node:path";

const root = process.cwd();
const base = "🧰️framework/🔨️modules/🏃️process";
const fail = (reason: string): never => { console.log(JSON.stringify({ ok: false, reason })); process.exit(1); };
const id = process.argv[2];
if (!id || process.argv.length !== 3) fail("expected exactly one run-record ID");
try {
  const runs = await import(resolve(root, base, "🏗️build/📜️run-record/🟦️.ts"));
  const identity = await import(resolve(root, base, "🔖️identity/🟦️.ts"));
  const warden = await import(resolve(root, base, "🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts"));
  const record = runs.readRunRecordV1(runs.runDirectoryV1(root, id));
  if (!record || record.id !== id || record.state !== "running" || !Number.isSafeInteger(record.pid) || record.pid < 1 || !Number.isSafeInteger(record.startedAtMs)) fail("missing or invalid running record");
  const recorded = (record as any).ownerProcess;
  if (!recorded || !Number.isSafeInteger(recorded.startedAtMs) || recorded.startedAtMs < 1) fail("owner birth missing from record");
  const owner = { pid: record.pid, startMs: recorded.startedAtMs };
  const verify = () => identity.processIdentityVerdictV1(owner, identity.readProcessStartV1(owner.pid)) === "same";
  if (!verify()) fail("owner absent, mismatched, or unreadable");
  const state = warden.readHostWardenStateV1();
  const rows = state?.tree ?? [];
  const byPid = new Map(rows.map((row: any) => [row.pid, row]));
  const descendant = (row: any): boolean => {
    const seen = new Set<number>();
    let parent = row.parent;
    while (Number.isSafeInteger(parent) && parent > 0 && !seen.has(parent)) {
      if (parent === owner.pid) return true;
      seen.add(parent);
      parent = (byPid.get(parent) as any)?.parent;
    }
    return false;
  };
  const cargo = rows.filter((row: any) => /(?:^|[\/\s])cargo(?:\s|$)/u.test(row.command) && descendant(row)).flatMap((row: any) => {
    const birth = identity.readProcessStartV1(row.pid);
    const start = warden.wardenProcessStartV1(row.pid);
    return typeof birth === "number" && birth >= owner.startMs && start ? [{ pid: row.pid, startMs: birth, start, command: row.command }] : [];
  });
  const cancellations = warden.readHostWardenCancelsBelowV1(owner.pid, record.startedAtMs).map((row: any) => ({ pid: row.pid, start: row.start, atMs: row.atMs, reason: row.reason, kind: row.kind, command: row.command, ancestors: row.ancestors }));
  if (!verify()) fail("owner changed during observation");
  console.log(JSON.stringify({ ok: true, id, owner: { ...owner, start: warden.wardenProcessStartV1(owner.pid) }, sampleAtMs: state?.atMs ?? null, cargo, cancellations }));
} catch (error) { fail(error instanceof Error ? error.message : String(error)); }
