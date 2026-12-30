import { spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, readFileSync, writeFileSync } from "node:fs";

async function write(stream, bytes) {
  if (!stream.write(bytes)) await once(stream, "drain");
}

async function emit(stream, bytes) {
  const block = "x".repeat(32768);
  while (bytes > 0) {
    const length = Math.min(bytes, block.length);
    await write(stream, block.slice(0, length));
    bytes -= length;
  }
}

/** 🪓 Writes diagnostics with emoji paths and pauses in the middle of a character, so that the reader gets chunk borders inside characters. */
async function emitPaths({ files, errorsEach, cuts }) {
  const lines = files.flatMap((file) => Array.from({ length: errorsEach }, (_, index) => `${file}(${index + 1},1): error TS2322: Type 'string' is not assignable to type 'number'.\n`));
  const bytes = Buffer.from(lines.join(""), "utf8");
  let start = 0, made = 0;
  for (let at = 1; at < bytes.length && made < cuts; at++) {
    if ((bytes[at] & 0xc0) !== 0x80 || at - start < bytes.length / (cuts + 1)) continue;
    await write(process.stdout, bytes.subarray(start, at));
    await new Promise((resolve) => setTimeout(resolve, 30));
    start = at;
    made++;
  }
  await write(process.stdout, bytes.subarray(start));
}

if (process.env.SEMIO_FIXTURE_ENDED) {
  const marker = process.env.SEMIO_FIXTURE_ENDED, seen = existsSync(marker) ? Number(readFileSync(marker, "utf8")) : 0;
  writeFileSync(marker, String(seen + 1));
  if (seen < Number(process.env.SEMIO_FIXTURE_ENDS)) process.kill(process.pid, "SIGKILL");
  process.stdout.write(`ceiling ${process.env.GOMEMLIMIT}\n`);
} else if (process.env.SEMIO_FIXTURE_TREE) {
  const grandchild = spawn(process.execPath, ["-e", "setTimeout(() => {}, 60000)"], { stdio: "ignore" });
  writeFileSync(process.env.SEMIO_FIXTURE_TREE, String(grandchild.pid));
  await new Promise((resolve) => setTimeout(resolve, 60000));
} else if (process.env.SEMIO_FIXTURE_PATHS) await emitPaths(JSON.parse(readFileSync(new URL("./compiler-output.json", import.meta.url), "utf8")).paths);
else {
  await emit(process.stdout, Number(process.env.SEMIO_FIXTURE_STDOUT_BYTES));
  await emit(process.stderr, Number(process.env.SEMIO_FIXTURE_STDERR_BYTES));
}
