const pids = new Set(process.argv.slice(2).map(Number));
const state = await new Response(Bun.stdin.stream()).json();
const queue = state.waiting ?? state.queued ?? state.waiters ?? [];
for (const row of queue) {
  if (!pids.has(row.pid)) continue;
  const { id, pid, label, operation, arrivedAtMs, request } = row;
  console.log(JSON.stringify({ id, pid, label, operation, arrivedAtMs, request }));
}
