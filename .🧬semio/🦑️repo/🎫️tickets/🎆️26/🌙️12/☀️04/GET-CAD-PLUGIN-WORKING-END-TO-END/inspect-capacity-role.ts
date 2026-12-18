const asked = Bun.argv.slice(2).map(Number);
for (const pid of asked) {
  if (!Number.isSafeInteger(pid) || pid <= 1) throw Error("Exact PID required");
  const sample = Bun.spawnSync(["/bin/ps", "-ww", "-p", String(pid), "-o", "pid=,ppid=,etime=,comm=,args="]);
  const row = sample.stdout.toString().trim();
  const roles = [...new Set(row.match(/--semio-[a-z-]+(?:=[a-z-]+)?|--(?:source|hold|sealed|promote|background|light)\b|\b(?:repo-mcp:install|tools exec|test-file|publish|promoter|promotion|cargo|dependencies ensure)\b/g) ?? [])];
  const codeIds = [...new Set(row.match(/\b[a-f0-9]{64}\b/g) ?? [])].slice(0,4);
  console.log(JSON.stringify({pid,status:sample.exitCode,roles,codeIds,tailChars:row.length}));
}
