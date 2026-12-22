const [ownerId, log] = process.argv.slice(2);
const owner = Number(ownerId);
if (!Number.isSafeInteger(owner) || owner <= 1 || !log) throw Error("The live Flow activation and log are required");

type Waiter = {
  pid: number;
  requester?: {pid: number};
  request: {id: string; label?: string; operation: string; priority: string};
};

const command = (pid: number): string => Bun.spawnSync(["ps", "-p", String(pid), "-o", "ppid=,command="], {stderr:"ignore"}).stdout.toString().trim();
const ownerCommand = command(owner);
if (!ownerCommand.includes("dev playground flow react prototype")) throw Error("The selected process is not the Flow activation");

while (command(owner) === ownerCommand) {
  if (/^\[dev\] serving flow for agent /m.test(await Bun.file(log).text())) break;
  const capacity = Bun.spawnSync(["repo", "capacity", "status", "--json"], {stderr:"ignore"});
  if (capacity.exitCode === 0) {
    const report = JSON.parse(capacity.stdout.toString()) as {waiters: Waiter[]};
    for (const {pid, requester, request} of report.waiters) {
      if (requester?.pid !== owner || request.priority === "top") continue;
      const stageRequest = request.label?.startsWith("stage:");
      const compilerGrowth = request.operation === "cargo-growth" && request.label?.startsWith("unit-growth:");
      if (!stageRequest && !compilerGrowth) continue;
      const stage = command(pid);
      if (!stage.startsWith(`${owner} `) || !stage.includes("/🧱️stages/📜️script.ts")) continue;
      const raised = Bun.spawnSync(["repo", "scheduler", "prioritize", request.id, "--priority=top"], {stderr:"ignore"});
      if (raised.exitCode === 0) console.log(`Prioritized ${request.label} for the current Flow activation`);
    }
  }
  await Bun.sleep(15_000);
}
