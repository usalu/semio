import { dlopen, ptr } from "bun:ffi";
import { spawnSync } from "node:child_process";

const processId = Number(process.argv[2]);
if (!Number.isSafeInteger(processId) || processId <= 0) throw new Error("Supply a live Cargo PID");
const observed = spawnSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command",
  `$p = Get-Process -Id ${processId} -ErrorAction Stop; [pscustomobject]@{name=$p.ProcessName;birth=$p.StartTime.ToUniversalTime().ToString("o");threads=@($p.Threads | ForEach-Object {$_.Id})} | ConvertTo-Json -Compress`],
  { encoding: "utf8", windowsHide: true, timeout: 10000 });
if (observed.status !== 0) throw new Error(observed.stderr);
const { name, birth, threads } = JSON.parse(observed.stdout);
if (name.toLowerCase() !== "cargo") throw new Error("The PID no longer identifies Cargo");

const wait = dlopen("advapi32.dll", {
  OpenThreadWaitChainSession: { args: ["u32", "ptr"], returns: "ptr" },
  CloseThreadWaitChainSession: { args: ["ptr"], returns: "void" },
  GetThreadWaitChain: { args: ["ptr", "u64", "u32", "u32", "ptr", "ptr", "ptr"], returns: "i32" },
});
const session = wait.symbols.OpenThreadWaitChainSession(0, null);
if (!session) throw new Error("Wait-chain session refused");
const types = ["", "CriticalSection", "SendMessage", "Mutex", "Alpc", "Com", "ThreadWait", "ProcessWait",
  "Thread", "ComActivation", "Unknown", "SocketIo", "SmbIo"];
const status = ["", "NoAccess", "Running", "Blocked", "PidOnly", "PidOnlyRpcss", "Owned", "NotOwned",
  "Abandoned", "Unknown", "Error"];
const layout = 280;
const chains = [];
try {
  for (const thread of threads) {
    const count = Buffer.alloc(4);
    count.writeUInt32LE(16);
    const nodes = Buffer.alloc(layout * 16);
    const cycle = Buffer.alloc(4);
    const ok = wait.symbols.GetThreadWaitChain(session, 0n, 1, thread, ptr(count), ptr(nodes), ptr(cycle));
    const steps = [];
    if (ok) for (let index = 0; index < count.readUInt32LE(); index++) {
      const offset = index * layout;
      const type = nodes.readUInt32LE(offset);
      const entry = { type: types[type] ?? type, status: status[nodes.readUInt32LE(offset + 4)] };
      if (type === 8) Object.assign(entry, { processId: nodes.readUInt32LE(offset + 8), threadId: nodes.readUInt32LE(offset + 12) });
      steps.push(entry);
    }
    chains.push({ thread, ok: Boolean(ok), cycle: Boolean(cycle.readUInt32LE()), steps });
  }
} finally {
  wait.symbols.CloseThreadWaitChainSession(session);
  wait.close();
}
console.log(JSON.stringify({ processId, birth, chains }));
