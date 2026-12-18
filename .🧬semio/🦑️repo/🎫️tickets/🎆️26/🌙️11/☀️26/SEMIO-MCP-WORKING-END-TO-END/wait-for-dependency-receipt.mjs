import { readFile } from "node:fs/promises";
import { setTimeout as delay } from "node:timers/promises";

const [path, id, pidText] = process.argv.slice(2);
const pid = Number(pidText);
if (!path || !id || !Number.isSafeInteger(pid) || pid <= 0) throw Error("Run receipt path, identity and PID required");
let missing = 0;
for (;;) {
  const receipt = await readFile(path, "utf8").then(JSON.parse).catch(() => undefined);
  if (receipt) {
    if (receipt.version !== 1 || receipt.id !== id || receipt.pid !== pid) throw Error("Wrong dependency run receipt");
    if (receipt.state === "failed") throw Error("Dependency run " + id + " failed with status " + receipt.exitCode);
    if (receipt.state === "finished") {
      if (receipt.exitCode !== 0 || !Number.isSafeInteger(receipt.finishedAtMs)) throw Error(`Dependency run ${id} finished with status ${receipt.exitCode}`);
      console.log(`Dependency run ${id} finished successfully`);
      break;
    }
  }
  try {
    process.kill(pid, 0);
    missing = 0;
  } catch (error) {
    if (error.code !== "ESRCH") throw error;
    if (++missing === 3) throw Error(`Dependency run ${id} exited without a success receipt`);
  }
  await delay(5000);
}
