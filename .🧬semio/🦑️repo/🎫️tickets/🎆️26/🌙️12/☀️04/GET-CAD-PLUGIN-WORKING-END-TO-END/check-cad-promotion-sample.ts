import { createInterface } from "node:readline";
import { Readable } from "node:stream";

const pid = Number(process.argv[2]);
if (process.platform !== "darwin" || !Number.isSafeInteger(pid) || pid < 2) throw Error("A live Darwin process ID is required");
const match = Bun.spawnSync(["/bin/ps", "-p", String(pid), "-o", "command="], { stderr: "ignore" });
if (match.exitCode || !match.stdout.toString().includes("cad-cad-rs:build")) throw Error("The requested process is not the active CAD build");
const sample = Bun.spawn(["/usr/bin/sample", String(pid), "2", "10"], { stdout: "pipe", stderr: "ignore" });
let written = 0;
const limit = setTimeout(() => sample.kill(), 10000);
try {
  for await (const line of createInterface({ input: Readable.fromWeb(sample.stdout as never) })) {
    if (written >= 24 || !/Call graph|^ +\+|^ +[0-9]+ .*(read|stat|Bun|poll|kevent|semaphore|open|close|dyld|spawn)/u.test(line)) continue;
    console.log(line.slice(0, 350));
    written++;
  }
  process.exitCode = await sample.exited;
} finally {
  clearTimeout(limit);
}
