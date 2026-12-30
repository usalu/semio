/** 📦️ Installs only the exact Pages candidate that passed the sealed release verification. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { dirname, join, relative } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const [proofId, guestCut, ...rest] = process.argv.slice(2);
assert.ok(/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(proofId ?? "") &&
  /^\/Users\/ueli\/\.l\/3f08\/c\/[a-f0-9]{12}$/u.test(guestCut ?? "") && !rest.length);
const ticket = dirname(fileURLToPath(import.meta.url));
const ledger = join(process.cwd(), ".cache/f/runs", proofId);
const destination = "/Users/ueli/Documents/layout.semio-tech.com";
const candidate = relative(process.cwd(), join(ticket, "🗑️generated", "c-closure"));
const hostDigest = "8db198a1df0c91fcafc2038929e9dabfea094065101eec334686f369d8b0f9c2";
const controller = new AbortController();
const abort = () => controller.abort();
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const candidateDigest = async at => sha(await readFile(join(at, ".semio-site.json")));
const run = (language, ...args) => new Promise((ok, fail) => {
  const child = spawn("repo", ["tools", "exec", "--light", "--language=en", language, "--", ...args], {
    stdio: "inherit", signal: controller.signal,
  });
  child.once("error", fail);
  child.once("close", (code, signal) =>
    code === 0 ? ok() : fail(Error(`${args[0]} ended with ${signal ?? code}`)));
});
process.once("SIGTERM", abort);
process.once("SIGINT", abort);
try {
  while (true) {
    const checked = JSON.parse(await readFile(join(ledger, "run.json"), "utf8"));
    assert.equal(checked.id, proofId);
    assert.ok(checked.command.includes("finish-layout-replay.mjs"));
    if (checked.state === "finished" || checked.state === "failed") {
      assert.ok(checked.state === "finished" && checked.exitCode === 0, "The private candidate did not pass release verification");
      break;
    }
    assert.equal(checked.state, "running");
    await delay(15_000, undefined, { signal: controller.signal });
  }
  const lines = (await readFile(join(ledger, "output.log"), "utf8")).split("\n");
  const matches = lines.filter(line => line.startsWith('{"acceptedCandidate":'));
  assert.equal(matches.length, 1, "The proof published exactly one acceptance receipt");
  const acceptance = JSON.parse(matches[0]);
  const siteReceipt = await candidateDigest(candidate);
  assert.deepEqual(acceptance, { acceptedCandidate: candidate, siteReceipt, guestCut, hostDigest });
  await run("bun", "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts", "promote",
    "--candidate", candidate, "--receipt-sha256", siteReceipt, "--destination", destination);
  assert.equal(await candidateDigest(destination), siteReceipt);
  assert.equal((await readFile(join(destination, "CNAME"), "utf8")).trim(), "layout.semio-tech.com");
  await run("node", join(ticket, "pages-guest-smoke.mjs"), destination, ".cache/b/p/m/browser/release/modules/📏️layout", guestCut);
  await run("bun", join(ticket, "pages-http-smoke.mjs"), destination);
  console.log(JSON.stringify({ installed: destination, siteReceipt, domain: "layout.semio-tech.com" }));
} finally {
  process.off("SIGTERM", abort);
  process.off("SIGINT", abort);
}
