import { execFileSync } from "node:child_process";
import { readdirSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { basename, join } from "node:path";

const query = (command: string, args: string[]) => execFileSync(command, args, { encoding: "utf8", timeout: 5000, maxBuffer: 8 * 1024 ** 2 }).trim();
console.log(query("/usr/bin/memory_pressure", ["-Q"]));
console.log(query("/usr/sbin/sysctl", ["vm.swapusage"]));
const rows = query("/bin/ps", ["-A", "-o", "pid=,ppid=,rss=,comm="]).split("\n").map(line => {
  const [pid, parent, rss, ...command] = line.trim().split(/\s+/);
  return { pid: Number(pid), parent: Number(parent), rssMiB: Math.round(Number(rss) / 1024), executable: basename(command.join(" ")) };
});
console.log(JSON.stringify({ biggest: rows.sort((a, b) => b.rssMiB - a.rssMiB).slice(0, 20) }));
for (const directory of [join(homedir(), "Library/Logs/DiagnosticReports"), "/Library/Logs/DiagnosticReports"]) {
  let names;
  try { names = readdirSync(directory); } catch { continue; }
  const reports = names.filter(name => /jetsam|memory|codex/i.test(name)).map(name => {
    const file = join(directory, name);
    const stat = statSync(file, { throwIfNoEntry: false });
    return { file, modified: stat?.mtime.toISOString(), bytes: stat?.size };
  }).filter(row => row.modified && Date.now() - Date.parse(row.modified) < 24 * 60 * 60 * 1000);
  console.log(JSON.stringify({ reports }));
}
