import { openSync, closeSync, existsSync } from "node:fs";
import { join, resolve } from "node:path";

const [output, label] = Bun.argv.slice(2);
if (!output || !label || !/^[a-z0-9-]+$/.test(label)) throw Error("Expected an output directory and a run label");
const directory = resolve(output);
const release = join(directory, label + ".release");
if (existsSync(release)) throw Error("The release marker must be absent at launch");
const log = openSync(join(directory, label + ".log"), "wx");
try {
  const cargo = Bun.spawn([
    "repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1",
    "--capture=" + join(directory, label + ".capture.json"), "--hold", "--",
    "test", "--locked", "--manifest-path", "🌎️hub/Cargo.toml",
    "-p", "semio-hub-draw", "-p", "semio-hub-draw-component", "--lib",
  ], { stdin: "pipe", stdout: log, stderr: log });
  const control = setInterval(() => {
    if (!existsSync(release)) return;
    clearInterval(control);
    cargo.stdin.end();
  }, 250);
  const interrupt = () => cargo.kill("SIGINT");
  const terminate = () => cargo.kill();
  process.once("SIGINT", interrupt);
  process.once("SIGTERM", terminate);
  try { process.exitCode = await cargo.exited; }
  finally {
    clearInterval(control);
    process.off("SIGINT", interrupt);
    process.off("SIGTERM", terminate);
  }
} finally {
  closeSync(log);
}
