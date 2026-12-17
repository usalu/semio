import { spawnSync } from "node:child_process";

const predicate = '(eventMessage CONTAINS[c] "out of application memory") OR (eventMessage CONTAINS[c] "memorystatus" AND (eventMessage CONTAINS[c] "kill" OR eventMessage CONTAINS[c] "pressure")) OR (eventMessage CONTAINS[c] "memory pressure" AND (process == "kernel" OR process == "runningboardd" OR process == "loginwindow"))';
const result = spawnSync("/usr/bin/log", ["show", "--last", "2h", "--style", "compact", "--predicate", predicate], {
  encoding: "utf8", timeout: 20_000, maxBuffer: 4 * 1024 ** 2,
});
if (result.stdout) process.stdout.write(result.stdout.split("\n").slice(-180).join("\n"));
if (result.stderr) process.stderr.write(result.stderr);
if (result.error) console.error(result.error.message);
process.exitCode = result.status ?? 1;
