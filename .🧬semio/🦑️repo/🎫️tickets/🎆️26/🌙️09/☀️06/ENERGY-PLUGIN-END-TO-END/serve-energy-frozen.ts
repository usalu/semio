/** 🧊️ Serves the energy editor from one frozen capture of the checkout, so live edits cannot break a build halfway.
 * usage: repo tools exec --light bun -- <this file> [--reuse <64-hex digest>]
 * Capturing prunes old checkout snapshots, so every snapshot that already exists is held by this process while it runs.
 * The child runs with unit-lookup-preload.ts, without which the unit cache recompiles about a fifth of the units in every run.
 * Output goes to <repo>/.cache/energy-frozen (outside the replicated tree); the digest of the capture is written to digest.txt there. */
import {spawn} from "node:child_process";
import {createWriteStream, existsSync, mkdirSync, readdirSync, writeFileSync} from "node:fs";
import {join, resolve} from "node:path";
import {checkoutSnapshotBaseV1, holdCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const repo = resolve(import.meta.dirname, "../../../../../../.."), out = join(repo, ".cache/energy-frozen"), base = checkoutSnapshotBaseV1(repo);
mkdirSync(out, {recursive: true});
const reuse = process.argv[2] === "--reuse" ? process.argv[3] : undefined;
if (reuse !== undefined && !/^[a-f0-9]{64}$/u.test(reuse)) throw Error("--reuse needs the 64 hex digest of a capture");
const held = new Set<string>();
const hold = async (): Promise<void> => {
  for (const id of existsSync(base) ? readdirSync(base).filter(name => /^[a-f0-9]{12}$/u.test(name)) : []) if (!held.has(id)) {await holdCheckoutSnapshotV1(repo, id); held.add(id);}
};
await hold();
const holder = setInterval(() => void hold(), 2000);
const stamp = new Date().toISOString().replace(/[:.]/gu, "-"), log = join(out, "serve-" + stamp + ".log"), sink = createWriteStream(log), started = Date.now();
const child = spawn("repo", ["./📜️script.ts", "dev", "playground", "energy", "react", "prototype", reuse ? "--source-cut=" + reuse : "--source-cut"], {
  cwd: repo, env: {...process.env, SEMIO_LANGUAGE: "en", SEMIO_BUILD_MODE: "prototype", SEMIO_OFFLOAD_FLEET_SLOTS: "0", SEMIO_VITE_HMR: "0", BUN_OPTIONS: "--preload " + join(import.meta.dirname, "unit-lookup-preload.ts")}, stdio: ["inherit", "pipe", "pipe"],
});
console.log(`[energy] pid ${child.pid}, ${held.size} existing snapshot(s) held, log ${log}`);
let seen = "";
const relay = (chunk: Buffer): void => {
  sink.write(chunk);
  process.stdout.write(chunk);
  seen = (seen + chunk.toString("utf8")).slice(-4000);
  const digest = /(?:digest |--source-cut=)([a-f0-9]{64})/u.exec(seen)?.[1];
  if (digest) writeFileSync(join(out, "digest.txt"), digest + "\n");
};
child.stdout!.on("data", relay);
child.stderr!.on("data", relay);
for (const signal of ["SIGINT", "SIGTERM"] as const) process.on(signal, () => child.kill(signal));
child.on("exit", code => {
  clearInterval(holder);
  sink.end(`[energy] ended ${code} after ${Math.round((Date.now() - started) / 1000)} s\n`, () => process.exit(code ?? 1));
});
