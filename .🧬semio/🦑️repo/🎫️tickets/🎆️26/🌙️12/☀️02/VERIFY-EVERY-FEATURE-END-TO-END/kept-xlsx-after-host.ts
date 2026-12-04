import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";

const pid = Number(process.argv[2]);
assert.ok(Number.isSafeInteger(pid) && pid > 1);
const url = "http://127.0.0.1:6073/";
const probe = fileURLToPath(new URL("./kept-xlsx-reopen-browser.ts", import.meta.url));
const deadline = performance.now() + 10 * 60 * 60 * 1000;
let ready = false;
while (performance.now() < deadline) {
  try {
    process.kill(pid, 0);
  } catch {
    throw Error("The ordinary S host owner exited before readiness");
  }
  ready = await fetch(url, { signal: AbortSignal.timeout(2000) }).then(response => response.ok, () => false);
  if (ready) break;
  await Bun.sleep(10000);
}
assert.ok(ready, "The ordinary S host did not become ready");
let code = 0;
for (const locale of ["en", "de"]) {
  const run = Bun.spawn([process.execPath, probe, locale, url], { stdout: "inherit", stderr: "inherit", env: process.env });
  if (await run.exited !== 0) code = 1;
}
process.exit(code);
