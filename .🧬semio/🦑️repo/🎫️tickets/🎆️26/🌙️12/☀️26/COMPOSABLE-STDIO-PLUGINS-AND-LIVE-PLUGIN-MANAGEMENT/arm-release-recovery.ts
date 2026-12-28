import assert from "node:assert/strict";
import { openSync, closeSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";

const workspace = new URL("../../../../../../../", import.meta.url);
const generated = new URL("🗑️generated/", import.meta.url);
const primaryLog = new URL("descriptors-recovered-image.log", generated);
const followOnLog = "follow-on-descriptor-ordered.log";

async function standardProducer(): Promise<string | undefined> {
  const log = await readFile(primaryLog, "utf8");
  for (const match of log.matchAll(/Run (\d{8}T\d{9}Z-\d+-[a-z0-9]+): output and log/gu)) {
    const id = match[1]!;
    const receipt = new URL(".cache/f/runs/" + id + "/run.json", workspace);
    const run = JSON.parse(await readFile(receipt, "utf8")) as { command: string };
    if (/run workspace:components.*describe stdio stdio-text stdio-image/u.test(run.command)) return id;
  }
  return undefined;
}

async function startProof(file: string, log: string, arguments_: string[]): Promise<number> {
  const fd = openSync(new URL(log, generated), "w");
  try {
    const process = Bun.spawn(["repo", fileURLToPath(new URL(file, import.meta.url)), ...arguments_, "--language=en"], {
      cwd: fileURLToPath(workspace), stdout: fd, stderr: fd,
    });
    return await process.exited;
  } finally {
    closeSync(fd);
  }
}

let id = await standardProducer();
console.log(id ? "Replacement descriptor receipt " + id : "Waiting for the managed descriptor admission receipt");
if (!process.argv.includes("--check-plan")) {
  while (!id) {
    await Bun.sleep(2000);
    id = await standardProducer();
  }
  const run = "--standard-run=" + id;
  const results = await Promise.all([
    startProof("verify-release-publication.ts", followOnLog, [run]),
    startProof("verify-live-hub-after-publication.ts", "live-hub-after-ordered-publication.log", [run, "--follow-on-log=" + followOnLog]),
  ]);
  assert.deepEqual(results, [0, 0], "Recovered publication or the native Hub smoke did not pass");
}
