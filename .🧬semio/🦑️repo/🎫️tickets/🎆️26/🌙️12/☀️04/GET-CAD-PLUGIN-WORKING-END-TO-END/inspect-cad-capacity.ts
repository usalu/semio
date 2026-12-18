const state = await new Response(Bun.stdin.stream()).json();
const choose = (row: Record<string, unknown>, fields: string[]) => Object.fromEntries(fields.filter(field => field in row).map(field => [field, row[field]]));
const host = state.host?.host ?? state.host;
const warden = state.warden;
const running = state.running ?? state.grants ?? [];
const pids = new Set(Bun.argv.slice(2).map(Number));
console.log(JSON.stringify({ host, floor: state.floorMegabytes, running: Array.isArray(running) ? running.map(row => choose(row, ["id", "pid", "operation", "label", "reservedMb", "reservedMegabytes", "heldMegabytes", "measuredMegabytes", "observedMegabytes", "servingSinceMs", "jobCount", "jobs", "state"])) : undefined, waiting: (state.waiting ?? state.queued ?? state.waiters ?? []).slice(0, 12).map(row => ({ ...choose(row, ["operation", "label", "pid", "requiredMegabytes", "arrivedAtMs"]), request: row.request && choose(row.request, ["operation", "label", "fixedMegabytes", "minimumMegabytes", "priority", "preferredJobs"]) })), subject: warden?.subjects?.top?.slice(0, 5), matched: warden?.tree?.filter(row => pids.has(row.pid) || pids.has(row.parent)), suspended: warden?.suspended }, null, 2));
