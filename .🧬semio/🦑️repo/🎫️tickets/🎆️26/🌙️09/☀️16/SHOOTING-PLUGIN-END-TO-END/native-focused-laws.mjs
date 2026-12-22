import {spawn} from "node:child_process";
import {createWriteStream} from "node:fs";
import {join} from "node:path";

const [binary, manifest, output, timeout, ...filters] = process.argv.slice(2);
const maximumMilliseconds = Number(timeout);
if (!Number.isSafeInteger(maximumMilliseconds) || maximumMilliseconds < 1) throw Error("A finite test limit is required");
const results = await Promise.all(filters.map(filter => new Promise(resolve => {
  const name = filter.replace(/[^a-z0-9._-]+/gi, "-");
  const log = createWriteStream(join(output, `shooting-law-${name}.log`));
  const child = spawn(binary, [filter, "--nocapture", "--test-threads=1"], {
    cwd: manifest,
    env: {...process.env, CARGO_MANIFEST_DIR: manifest, RUST_MIN_STACK: "67108864"},
    stdio: ["ignore", "pipe", "pipe"],
  });
  child.stdout.pipe(log, {end: false});
  child.stderr.pipe(log, {end: false});
  const timer = setTimeout(() => child.kill("SIGTERM"), maximumMilliseconds);
  child.on("error", error => log.write(`${error.message}\n`));
  child.on("close", (status, signal) => {
    clearTimeout(timer);
    log.end(() => resolve({filter, status, signal}));
  });
})));
console.log(JSON.stringify(results));
if (results.some(result => result.status !== 0)) process.exitCode = 1;
