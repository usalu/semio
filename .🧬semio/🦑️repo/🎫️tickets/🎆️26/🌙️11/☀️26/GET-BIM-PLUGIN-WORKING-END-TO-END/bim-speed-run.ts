/** 🚦 Runs the complete candidate benchmark and publishes its proof only after a pinned recheck. */
import { createHash } from "node:crypto";
import { spawn } from "node:child_process";
import { mkdir, realpath } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { readSealedBimPagesCandidateV1 } from "./pages-install.ts";
import { readPagesAcceptanceRecordV1 } from "./bim-pages-acceptance-bundle.mjs";
import { verifyPagesBrowserProofV1 } from "./bim-acceptance-runner.mjs";
import { verifyPagesSuiteEvidenceV1 } from "./bim-pages-visual-verdict.mjs";
import { bimSpeedProofV1, checkBimSpeedReportV1, readSpeedReportV1, verifyBimSpeedProofV1 } from "./bim-speed-proof.ts";
import { captureBrowserSuiteV1 } from "./bim-browser-suite.mjs";
import { withBimBrowserRuntimeV1 } from "./bim-browser-runtime.ts";
import { publishBimProofV1 } from "./bim-proof-publication.mjs";
import { readGuardedBimBuildV1 } from "./bim-compiled-component.ts";
import { withVerifiedCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const ticket = dirname(fileURLToPath(import.meta.url));
const sha = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
const models = ["house", "office", "empty"] as const;

/** 🛂️ Runs one benchmark under the same browser memory admission as the full acceptance scenarios. */
export async function runSpeedModelV1(script: string, origin: string, model: string, output: string, launch: (args: string[]) => Promise<number>): Promise<void> {
  const status = await launch(["capacity", "run", "--memory=3072", "--cpu=1", "--", "repo", "tools", "exec", "--light", "bun", "--", script, "--url", origin, "--model", model, "--out", output]);
  if (status !== 0) throw Error("Speed execution failed: " + model);
}

/** 🛂 Requires the candidate, browser proof and separately guarded build before speed work. */
export function speedRunArgumentsV1(args: string[]) {
  if (args.length !== 14 || args[0] !== "--candidate" || args[2] !== "--browser-proof" || args[4] !== "--browser-proof-pin" || args[6] !== "--out" || args[8] !== "--source-origin" || args[10] !== "--guarded-build" || args[12] !== "--guarded-build-sha256") throw Error("Usage: --candidate <absolute> --browser-proof <absolute> --browser-proof-pin <sha256> --out <new absolute directory> --source-origin <absolute> --guarded-build <absolute> --guarded-build-sha256 <sha256>");
  if (![args[1],args[3],args[7],args[9],args[11]].every(value => isAbsolute(value ?? "")) || ![args[5],args[13]].every(value => /^[a-f0-9]{64}$/u.test(value ?? ""))) throw Error("Invalid paths or proof pin");
  return {candidate:args[1]!,browser:args[3]!,browserPin:args[5]!,out:args[7]!,sourceOrigin:args[9]!,build:args[11]!,buildPin:args[13]!};
}

async function main(args: string[]) {
  const options = speedRunArgumentsV1(args);
  const sourceOrigin = await realpath(options.sourceOrigin);
  const candidate = await realpath(options.candidate);
  const out = resolve(options.out); const location = relative(ticket, join(await realpath(dirname(out)), out.split(/[/\\]/u).at(-1)!));
  if (!location || location.startsWith("..") || isAbsolute(location)) throw Error("Output must be a new directory inside the ticket");
  let withdraw: (()=>Promise<void>)|undefined;
  const controller = new AbortController(); const abort = () => controller.abort();
  process.once("SIGINT", abort); process.once("SIGTERM", abort);
  try {
    const { signal } = controller;
    const proofBytes = await readPagesAcceptanceRecordV1(options.browser, "browser", signal);
    const parsed = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(proofBytes));
    const browser = verifyPagesBrowserProofV1(proofBytes, options.browserPin, parsed);
    const identity = { candidateSha256: browser.candidateSha256, releaseSha256: browser.releaseSha256, componentSha256: browser.componentSha256, sourceCut: browser.sourceCut, provenanceSha256: browser.provenanceSha256, suiteSha256: browser.suiteSha256 };
    const verifyCandidate = async () => {
      const { view } = await readSealedBimPagesCandidateV1(candidate, identity.candidateSha256, controller.signal);
      const releaseBytes = await view.readFile("release.json");
      if (sha(releaseBytes) !== identity.releaseSha256) throw Error("Release differs from browser proof");
      const release = JSON.parse(releaseBytes.toString("utf8"));
      const tree = release.trees?.[0];
      if (typeof tree !== "string" || !/^\/[^/]+\/$/u.test(tree)) throw Error("Invalid release tree");
      const receipt = JSON.parse((await view.readFile(tree.slice(1) + "🏬️bim/🧾️receipt.json")).toString("utf8"));
      if (receipt.wasmSha256 !== identity.componentSha256) throw Error("Component differs from browser proof");
    };
    await verifyPagesSuiteEvidenceV1(dirname(options.browser), browser.suiteSha256, signal);
    await verifyCandidate();
    const build=await readGuardedBimBuildV1(options.build,options.buildPin,signal);
    if(build.candidateDigest!==browser.sourceCut||build.compiler.componentSha256!==browser.componentSha256||build.compiler.provenanceSha256!==browser.provenanceSha256)throw Error("Guarded build differs from browser proof");
    await withVerifiedCheckoutSnapshotV1({ workspace: sourceOrigin, digest: browser.sourceCut, signal, immutableFiles: true }, async held => withBimBrowserRuntimeV1({sourceRoot:held.root,sourceCut:browser.sourceCut,buildPath:options.build,buildPin:options.buildPin,signal},async runtime=>{
      const suite = await captureBrowserSuiteV1({ folder: join(ticket, "🗑️generated"), sourceRoot: held.root, runtime, signal });
      try {
        if (suite.digest !== browser.suiteSha256) throw Error("Captured speed suite differs from browser acceptance");
        const { serveCompactCandidateV1 } = await import(pathToFileURL(join(suite.root, "site", "compact-host.mjs")).href);
        await mkdir(out);
        const host = await serveCompactCandidateV1(candidate, identity.candidateSha256, signal);
        try {
          const hashes: Record<string,string> = {};
          for (const model of models) {
            signal.throwIfAborted();
            await suite.verify();
            const path = join(out, model + ".json");
            await runSpeedModelV1(join(suite.root, "bim-editor-speed.ts"), host.origin, model, path, async args => {
              const child = spawn("repo", args, { cwd: process.cwd(), env: { ...process.env, SEMIO_LANGUAGE: "en", BIM_SOURCE_ROOT: suite.runtimeRoot }, stdio: "inherit", signal });
              return new Promise<number>((done, reject) => { child.once("error", reject); child.once("close", code => done(code ?? 1)); });
            });
            const report = await readSpeedReportV1(out,model,signal);
            checkBimSpeedReportV1(JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(report)), model);
            hashes[model] = sha(report);
          }
          await suite.verify();
          const bytes=Buffer.from(JSON.stringify(bimSpeedProofV1(identity,hashes),null,2)+"\n");
          const verify=async()=>{await suite.verify();await verifyCandidate();await verifyBimSpeedProofV1(bytes,identity,out,signal);};
          withdraw=await publishBimProofV1(join(out,"pages-speed-proof.json"),bytes,verify,signal);
        } finally { await host.close(); }
      } finally { await suite.close(); }
    }));
    signal.throwIfAborted();
    console.log("Speed proof: " + join(out, "pages-speed-proof.json"));
  } catch(error) {
    if(withdraw)await withdraw();
    throw error;
  } finally { process.off("SIGINT", abort); process.off("SIGTERM", abort); }
}
if (import.meta.main) await main(process.argv.slice(2));
