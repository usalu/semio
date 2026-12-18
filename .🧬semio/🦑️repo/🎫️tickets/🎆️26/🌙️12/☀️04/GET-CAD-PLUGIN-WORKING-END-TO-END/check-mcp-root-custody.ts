const pids = new Set(process.argv.slice(2).map(Number));
const proc = Bun.spawn(["/bin/ps", "-axo", "pid=,ppid=,state=,etime=,comm="], { stdout: "pipe", stderr: "ignore" });
const rows = new Map((await new Response(proc.stdout).text()).split("\n").flatMap(line => {
  const parsed = line.match(/^\s*(\d+)\s+(\d+)\s+(\S+)\s+(\S+)\s+(.*)$/u);
  return parsed ? [[Number(parsed[1]), { pid: Number(parsed[1]), parent: Number(parsed[2]), state: parsed[3], elapsed: parsed[4], executable: parsed[5]?.split("/").at(-1) }]] : [];
}));
if (await proc.exited) throw Error("process listing failed");
for (const pid of pids) {
  const ancestry = [];
  let cursor = pid;
  for (let hop = 0; hop < 6; hop++) {
    const row = rows.get(cursor);
    if (!row) break;
    ancestry.push(row);
    if (row.pid < 2) break;
    cursor = row.parent;
  }
  const children = [...rows.values()].filter(row => row.parent === pid);
  const fds = Bun.spawn(["/usr/sbin/lsof", "-a", "-p", String(pid), "-d", "0,1", "-F", "ftn"], { stdout: "pipe", stderr: "ignore" });
  const timeout = setTimeout(() => fds.kill(), 2500);
  try {
    const lines = (await new Response(fds.stdout).text()).split("\n");
    console.log(JSON.stringify({ pid, ancestry, children, stdio: lines.filter(line => /^[ft]/u.test(line)).slice(0, 12), fdQuery: await fds.exited }));
  } finally { clearTimeout(timeout); }
}
