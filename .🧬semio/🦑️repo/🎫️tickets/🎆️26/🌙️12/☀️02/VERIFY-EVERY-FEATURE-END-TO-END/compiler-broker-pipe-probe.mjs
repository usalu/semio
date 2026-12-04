import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { createServer } from "node:net";
import { fileURLToPath } from "node:url";
import { join, resolve } from "node:path";

const [compiler, source] = process.argv.slice(2);
assert.equal(process.platform, "win32");
assert.ok(compiler && source, "Pass the repository compiler and scheduler source paths");
const output = fileURLToPath(new URL("./🗑️generated/admission-pipe/", import.meta.url));
await mkdir(output, { recursive: true });
const wrapper = join(output, "scheduler.exe");
const input = join(output, "probe.rs");
const compiled = Bun.spawnSync([
  compiler, "--crate-name", "semio_build_scheduler_probe", "--edition=2021", resolve(source), "-o", wrapper,
]);
assert.equal(compiled.exitCode, 0, compiled.stderr.toString());
await Bun.write(input, "pub const PROBE: u32 = 1;\n");

const endpoint = "\\\\.\\pipe\\semio-admission-turn-" + process.pid;
const reports = [];
const sockets = new Set();
const server = createServer(socket => {
  sockets.add(socket);
  socket.once("close", () => sockets.delete(socket));
  let buffered = "";
  socket.on("data", chunk => {
    buffered += chunk;
    for (let end = buffered.indexOf("\n"); end >= 0; end = buffered.indexOf("\n")) {
      const row = JSON.parse(buffered.slice(0, end));
      buffered = buffered.slice(end + 1);
      reports.push(row);
      if (row.op === "admit") {
        socket.write('{"v":1,"op":"verdict","admitted":false}\n{"v":1,"op":"verdict","admitted":true}\n');
      }
    }
  });
});
await new Promise((accept, reject) => {
  server.once("error", reject);
  server.listen(endpoint, accept);
});
const child = Bun.spawn([
  wrapper, compiler, "--crate-name", "admission_pipe_probe", "--crate-type", "lib",
  "--emit=metadata", "--out-dir", output, input,
], {
  env: { ...process.env, SEMIO_BUILD_BROKER: endpoint, SEMIO_BUILD_PASS: "pipe-probe",
    CARGO_PKG_NAME: "admission-pipe-probe", CARGO_PKG_VERSION: "0.1.0" },
  stdout: "ignore", stderr: "pipe",
});
const diagnostics = new Response(child.stderr).text();
let timer;
try {
  const result = await Promise.race([
    child.exited, new Promise(accept => { timer = setTimeout(() => accept("timeout"), 5000); }),
  ]);
  assert.notEqual(result, "timeout", JSON.stringify(reports.map(row => row.op)));
  assert.equal(result, 0, await diagnostics);
  assert.equal(reports[0]?.op, "admit");
  assert.equal(reports.at(-1)?.op, "done");
  assert.equal(reports.at(-1)?.exit, 0);
  console.log(reports.map(row => row.op).join(" → "));
} finally {
  clearTimeout(timer);
  for (const socket of sockets) socket.destroy();
  server.close();
  await child.exited;
}
