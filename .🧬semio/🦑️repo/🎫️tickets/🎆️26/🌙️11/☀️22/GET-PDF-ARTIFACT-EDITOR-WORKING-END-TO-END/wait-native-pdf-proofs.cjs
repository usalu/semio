const {spawn,spawnSync} = require("node:child_process");
const {join} = require("node:path");
const {setTimeout: delay} = require("node:timers/promises");
const {releaseDiskReady} = require("./release-disk.cjs");

const [replacement, search, counter] = process.argv.slice(2);
if (process.argv.length !== 5) throw Error("Supply the replacement source, search source and broker counter source");
const checks = [
  ["targeted-replacement-model.cjs", replacement, search],
  ["broker-module-paths-native.cjs", counter],
];
const stop = new AbortController();
let child;
for (const signal of ["SIGINT","SIGTERM"]) process.once(signal, () => {
  stop.abort();
  child?.kill(signal);
});
function status() {
  const sample = spawnSync("repo", ["capacity", "status", "--json"], {encoding:"utf8",timeout:10000});
  if (sample.status !== 0) return null;
  try { return JSON.parse(sample.stdout); }
  catch { return null; }
}
async function run() {
  while (!stop.signal.aborted) {
    const report = status();
    if (report?.evaluation?.headroomMegabytes >= 256 && releaseDiskReady(report?.disk)) break;
    console.log("Waiting outside admission", JSON.stringify({ available: report?.evaluation?.headroomMegabytes, disk: report?.disk?.level, freeBytes: report?.disk?.volume?.freeBytes }));
    try { await delay(30000, undefined, {signal:stop.signal}); }
    catch (error) { if (!stop.signal.aborted) throw error; }
  }
  for (const [file, ...args] of checks) {
    if (stop.signal.aborted) break;
    child = spawn("repo", ["capacity", "run", "--memory=256", "--", process.execPath, join(__dirname, file), ...args], {stdio:"inherit"});
    const code = await new Promise((resolve,reject) => {
      child.once("error", reject);
      child.once("exit", (status, signal) => resolve(status ?? signal ?? 1));
    });
    console.log(file, code);
    if (code !== 0) process.exitCode = 1;
  }
  if (stop.signal.aborted) process.exitCode = 130;
}
run().catch(error => { console.error(error.message); process.exitCode = 1; });
