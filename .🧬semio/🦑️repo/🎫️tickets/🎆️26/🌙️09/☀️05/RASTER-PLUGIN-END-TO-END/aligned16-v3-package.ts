import assert from "node:assert/strict";
import { copyFile, mkdir, readFile, writeFile } from "node:fs/promises";
import { constants } from "node:fs";
import { homedir } from "node:os";
import { basename, dirname, isAbsolute, join, resolve } from "node:path";

const root = join(import.meta.dir, "🗑️generated");
const generation = "aligned16-v3-release";
const port = 6195;
const url = "http://127.0.0.1:" + port + "/?plugin=raster&example=demo";
const capture = join(root, generation + "-capture.json");
const retained = join(root, generation + ".wasm");
const stripped = join(root, generation + ".nodebug.wasm");
const web = join(root, generation + "-web");
const stem = "semio_hub_raster_component";
const environment = { ...Bun.env, SEMIO_LANGUAGE: "en", SEMIO_OFFLOAD: "never", SEMIO_FLEET_FETCH: "off" };
const spawn = (args: string[], extra: Record<string, string> = {}) => Bun.spawn(["repo", ...args], {
  env: { ...environment, ...extra }, stdin: "pipe", stdout: "inherit", stderr: "inherit",
});
const run = async (args: string[], extra: Record<string, string> = {}) => {
  const proc = spawn(args, extra);
  await proc.stdin.end();
  assert.equal(await proc.exited, 0, "Failed " + args[0]);
};
const digest = (data: Uint8Array | string) => new Bun.CryptoHasher("sha256").update(data).digest("hex");
const hash = async (file: string) => {
  const sha = new Bun.CryptoHasher("sha256");
  for await (const part of Bun.file(file).stream()) sha.update(part);
  return sha.digest("hex");
};

const proof = await Bun.file(join(root, generation + "-proof.json")).json();
assert.equal(proof.candidate, "aligned16-v3");
const appProof = proof.candidates.find((row: {path:string}) => row.path.endsWith("✏️editor/🖥️app/🦀️.rs"));
assert.equal(appProof?.sha256, "cabcdf40f6fd34002f8af5ff011481487484240b3b89e7e687d46a143f39715d", "Bound catalog proof source");
const cancellationProof = proof.candidates.find((row: {path:string}) => row.path.endsWith("⏳️operation-progress/🦀️.rs"));
assert.equal(cancellationProof?.sha256, "ef1c4dac85c5f4526055c4813d3fd94ae39423f532a4412c85fc9aee1d3a452a", "Bound cancellation source");
assert.equal(proof.port, port);
assert.equal(resolve(proof.artifact), retained);
const cap = await Bun.file(capture).json();
assert.equal(proof.receiptSha256, cap.receipt.sha256, "Stage proof receipt digest");
assert.equal(cap.exit.status, 0);
const receiptPath = resolve(cap.receipt.path);
assert.equal(await hash(receiptPath), cap.receipt.sha256, "Managed receipt digest");
const receipt = await Bun.file(receiptPath).json();
const output = receipt.units.flatMap((unit: any) => unit.artifacts ?? []).filter((entry: any) => basename(receipt.strings[entry.path]) === stem + ".wasm");
assert.equal(output.length, 1);
assert.match(output[0].sha256 ?? "", /^[0-9a-f]{64}$/);
assert.equal(proof.artifactSha256, output[0].sha256, "Stage proof artifact digest");
assert.equal(await hash(retained), output[0].sha256, "Retained managed component");

await run(["capacity", "run", "--memory=1152", "--", "repo", "tools", "exec", "--light", "bun", "--",
  join(root, "prepare-raster-browser-guest.ts"), "strip", retained, stripped]);
await mkdir(web);
const transpiler = resolve(".cache/b/p/m/browser/prototype/tools/native-transpile/darwin/semio-native-transpile");
assert(await Bun.file(transpiler).exists());
await run(["capacity", "run", "--memory=2048", "--", transpiler, "transpile", stripped, "-o", web,
  "--name", stem, "--instantiation", "async", "--map", "semio:framework/pure=./🟨️.js", "--map", "semio:framework/host-async=./🟨️.js"]);
await run(["tools", "exec", "--light", "bun", "--", join(root, "prepare-raster-browser-guest.ts"), "rewrite", join(web, stem + ".js")]);
const preview = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", join(root, "react-surface-preview.ts")], {
  env: { ...environment, RASTER_REACT_PREVIEW_PORT: String(port), RASTER_REACT_PREVIEW_GUEST: resolve(web) },
  stdin: "ignore", stdout: "pipe", stderr: "inherit",
});
let previewOutput = "";
const previewLog = (async () => {
  const decoder = new TextDecoder();
  for await (const chunk of preview.stdout) {
    const text = decoder.decode(chunk, { stream: true });
    previewOutput += text;
    process.stdout.write(text);
  }
  previewOutput += decoder.decode();
})();
try {
  let ready = false;
  const listening = "Raster React rebuilt guest preview http://127.0.0.1:" + port + "/";
  for (let attempt = 0; attempt < 80; attempt++) {
    assert.equal(preview.exitCode, null, "Candidate preview exited");
    if (previewOutput.includes(listening) && (await fetch(url).catch(() => undefined))?.ok) { ready = true; break; }
    await Bun.sleep(250);
  }
  assert(ready, "Candidate React preview did not start");
  const assets: Array<{ name: string; sha256: string; bytes: number }> = [];
  for (const suffix of [".js", ".core.wasm", ".core2.wasm", ".core3.wasm"]) {
    const file = stem + suffix;
    const response = await fetch(new URL("/🔌️plugin-modules/🖨️raster/" + file, url));
    assert(response.ok && response.body);
    const sha = new Bun.CryptoHasher("sha256");
    for await (const part of response.body) sha.update(part);
    const served = sha.digest("hex");
    assert.equal(served, await hash(join(web, file)), "Served asset " + file);
    assets.push({ name: file, sha256: served, bytes: Bun.file(join(web, file)).size });
  }
  await writeFile(join(root, generation + "-web-proof.json"), JSON.stringify({ candidate: proof.candidate, port, receiptSha256: proof.receiptSha256, artifactSha256: proof.artifactSha256, assets }, null, 2) + "\n", { flag: "wx" });
  console.log("[ALIGNED16 V3] Preview package verified", url);
  const occupied = Bun.file(join(root, "raster-selection-headful-read.json"));
  if (await occupied.exists()) {
    const { run } = await occupied.json();
    assert.match(run, /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/);
    for (;;) {
      const state = await Bun.file(join(".cache/f/runs", run, "run.json")).json();
      if (typeof state.exitCode === "number") break;
      await Bun.sleep(1000);
    }
  }
  const gesture = join(root, "..", "raster-react-tool-gestures.ts");
  const browser = ["capacity", "run", "--memory=1280", "--", "repo", "tools", "exec", "--light", "bun", "--", gesture, url];
  const bench = Bun.spawn(["repo", ...browser], { env: { ...environment, RASTER_WAND_AFTER_BUCKET_SETTLED: "1" }, stdin: "ignore", stdout: "pipe", stderr: "inherit" });
  let benchmarkOutput = "";
  const decoder = new TextDecoder();
  for await (const chunk of bench.stdout) {
    const text = decoder.decode(chunk, { stream: true });
    benchmarkOutput += text;
    process.stdout.write(text);
  }
  benchmarkOutput += decoder.decode();
  const exit = await bench.exited;
  const witness = /Magic wand drew a contrasting selection boundary\s*\{([\s\S]*?)\}/u.exec(benchmarkOutput)?.[1];
  const black = witness === undefined ? null : Number(/\bblack:\s*(\d+)/u.exec(witness)?.[1] ?? NaN);
  const white = witness === undefined ? null : Number(/\bwhite:\s*(\d+)/u.exec(witness)?.[1] ?? NaN);
  console.log("[ALIGNED16 V3] Actual Wand boundary counts", {black, white, exit});
  assert.equal(exit, 0, "Headed gesture workflow failed");
  assert.deepEqual([black, white], [136, 104], "Wand boundary differs from the independently measured baseline");
  console.log("[ALIGNED16 V3] Plain browser benchmark complete", url);
} finally {
  if (preview.exitCode === null) {
    preview.kill();
    if (await Promise.race([preview.exited.then(() => true), Bun.sleep(5000).then(() => false)]) === false) preview.kill("SIGKILL");
    await preview.exited;
  }
  await previewLog;
}
