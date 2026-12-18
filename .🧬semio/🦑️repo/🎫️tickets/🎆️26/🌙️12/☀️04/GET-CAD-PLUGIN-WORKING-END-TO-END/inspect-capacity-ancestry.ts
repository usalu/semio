const state = await new Response(Bun.stdin.stream()).json();
const table = Bun.spawnSync(["/bin/ps", "-axo", "pid=,ppid=,uid=,rss=,stat=,comm="], { stderr: "ignore" });
if (table.exitCode !== 0) throw Error("Process table unavailable");
const rows = new Map<number, { pid:number; parent:number; uid:number; rssMiB:number; state:string; command:string }>();
for (const line of table.stdout.toString().split("\n")) {
  const match = /^\s*(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\S+)\s+(.+)$/.exec(line);
  if (!match) continue;
  const [, pid, parent, uid, rss, state, command] = match;
  rows.set(Number(pid), { pid:Number(pid), parent:Number(parent), uid:Number(uid), rssMiB:Math.round(Number(rss)/1024), state, command:command.split("/").at(-1) ?? command });
}
const chain = (pid:number) => {
  const result = [];
  for (let row = rows.get(pid); row && result.length < 8; row = rows.get(row.parent)) {
    result.push(row);
    if (row.pid === 1) break;
  }
  return result;
};
const asked = new Set(Bun.argv.slice(2).map(Number));
const selected = [...rows.values()].filter(row => chain(row.pid).some(item => asked.has(item.pid))).slice(0, 40);
console.log(JSON.stringify({ selected, requested: [...asked].map(chain), codex: [...rows.values()].filter(row => /Codex|ChatGPT/i.test(row.command)).map(({pid,parent,rssMiB,state,command}) => ({pid,parent,rssMiB,state,command})).slice(0,20),
  services:(state.running ?? state.grants ?? []).filter((row: {label?:string}) => row.label?.includes("mcp")).map((row: {label:string;pid:number}) => ({label:row.label,chain:chain(row.pid)})) }));
