const pid = Number(Bun.argv[2]);
if (!Number.isSafeInteger(pid) || pid <= 1) throw Error("Exact dependency worker PID required");
const status = Bun.spawnSync(["/bin/ps", "-p", String(pid), "-o", "state=,time=,etime="], { stderr: "ignore" });
const files = Bun.spawnSync(["/usr/sbin/lsof", "-b", "-n", "-P", "-p", String(pid), "-F", "tfni"], { stderr: "ignore", timeout: 5000 });
const lines = files.stdout.toString().split("\n");
const classes = { network:0, dependency:0, rust:0, tool:0, files:0 };
for (const line of lines) {
  if (line === "tIPv4" || line === "tIPv6") classes.network++;
  if (!line.startsWith("n/")) continue;
  classes.files++;
  if (line.includes("/.cache/b/d/")) classes.dependency++;
  else if (line.includes("/.cache/b/r/")) classes.rust++;
  else if (line.includes("/.cache/b/t/")) classes.tool++;
}
console.log(JSON.stringify({ pid, state:status.stdout.toString().trim(), inspected:files.exitCode===0, classes }));
