// A child exits after an abort, yet one of its pipes never ends, so `close` never comes (seen with Bun 1.4.2 on macOS).
// Run: bun repro.mjs [rounds] [iterate|data]   (or the same with node, to compare)
import {spawn} from "node:child_process";

const child = `console.error("scanning");process.on("SIGTERM",()=>setTimeout(()=>{console.log("closed safely");process.exit(0)},100));console.log("ready");setInterval(()=>{},1000);`;
const rounds = Number(process.argv[2] ?? 20), mode = process.argv[3] ?? "iterate";
let stuck = 0;
for (let round = 0; round < rounds; round++) {
  const controller = new AbortController();
  const running = spawn(process.execPath, ["-e", child], {stdio: ["ignore", "pipe", "pipe"], signal: controller.signal});
  running.on("error", () => {});
  const ended = [];
  const read = async (name, stream) => {
    if (mode === "data") {
      stream.on("data", (part) => { if (String(part).includes("ready")) controller.abort(); });
      await new Promise((done) => stream.once("end", done));
    } else for await (const part of stream) if (String(part).includes("ready")) controller.abort();
    ended.push(name);
  };
  void read("stdout", running.stdout);
  void read("stderr", running.stderr);
  const closed = await new Promise((done) => {
    running.once("close", () => done(true));
    setTimeout(() => done(false), 5000).unref?.();
  });
  if (!closed) {
    stuck++;
    console.log(`round ${round}: exit ${running.exitCode}, ended ${ended.join(",") || "none"}, no close after 5 s`);
    running.stdout.destroy();
    running.stderr.destroy();
  }
}
console.log(`${mode}: ${stuck} of ${rounds} rounds without close`);
process.exit(0);
