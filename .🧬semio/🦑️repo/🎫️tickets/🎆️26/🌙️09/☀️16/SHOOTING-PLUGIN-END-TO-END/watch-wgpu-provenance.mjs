/** 📜 Preserves the actual renderer compiler bytes and verifies the managed browser endpoints. */
import assert from "node:assert/strict";
import {spawn} from "node:child_process";
import {createHash} from "node:crypto";
import {createReadStream} from "node:fs";
import {copyFile, mkdir, readFile, readdir} from "node:fs/promises";
import {dirname, join} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {fileURLToPath} from "node:url";

const [log, owner, launcher, evidence = "wgpu-fresh-provenance"] = process.argv.slice(2);
assert.match(evidence, /^[a-z0-9][a-z0-9-]*$/u);
assert.match(owner, /^[1-9][0-9]*$/u);
const ticket = dirname(fileURLToPath(import.meta.url));
const generated = join(ticket, "🗑️generated", evidence);
await mkdir(generated, {recursive:true});
const digest = async path => {
  const sha = createHash("sha256");
  for await (const chunk of createReadStream(path)) sha.update(chunk);
  return sha.digest("hex");
};
const deadline = Date.now() + 7_200_000;
let observation;
let browser;
while (Date.now() < deadline) {
  process.kill(Number(owner), 0);
  const output = await readFile(log, "utf8");
  browser = /^WGPU browser ready: (https?:\/\/[^\s]+)/mu.exec(output)?.[1];
  const publication = [...output.matchAll(/^\[renderer-wasm\] Published \d+ owned browser files: (.+)$/gmu)].at(-1);
  if (publication && observation?.publicationIndex !== publication.index) {
    observation = undefined;
    const prefix = output.slice(0, publication.index);
    const lanes = [...new Set([...prefix.matchAll(/^CARGO_BUILD_BUILD_DIR=(.+)$/gmu)].reverse().map(match => match[1]))];
    for (const lane of lanes) {
      const provenance = join(lane, "semio-wasm-provenance");
      const entries = await readdir(provenance).catch(error => {
        if (error.code === "ENOENT") return [];
        throw error;
      });
      for (const entry of entries) {
        const path = join(provenance, entry, "wasm.json");
        const bytes = await readFile(path, "utf8").catch(error => {
          if (error.code === "ENOENT") return "";
          throw error;
        });
        if (!bytes) continue;
        const record = JSON.parse(bytes);
        if (record.kind !== "wgpu-wasm" || record.outputDirectory !== publication[1].trim()) continue;
        const matches = await Promise.all(record.outputs.map(async file => await digest(file.path) === file.sha256));
        if (!matches.every(Boolean)) continue;
        assert.equal(await digest(record.compiler.path), record.compiler.sha256);
        assert.equal(await digest(record.raw.path), record.raw.sha256);
        const retained = join(generated, "wgpu-current-observation.json");
        await copyFile(path, retained);
        await copyFile(record.compiler.path, join(generated, "wgpu-authentic-compiler.json"));
        await copyFile(record.raw.path, join(generated, "wgpu-authentic-raw.wasm"));
        observation = {retained, root: record.sourceCut.root, publicationIndex: publication.index};
        console.log("Captured renderer observation from "+path);
        break;
      }
      if (observation) break;
    }
  }
  if (observation && browser) break;
  await delay(2500);
}
assert.ok(observation && browser, "Expected compiler observation and managed browser listener");
const [status, signal] = await new Promise((resolve, reject) => {
  const child = spawn(launcher, ["--language=en", "tools", "exec", "--light", "bun", "--",
    join(ticket, "wgpu-live-provenance.mjs"), observation.retained, observation.root, owner, new URL(browser).origin, generated],
    {stdio:"inherit"});
  child.once("error", reject);
  child.once("close", (...args) => resolve(args));
});
assert.equal(status, 0, signal ?? "The live provenance check failed");
