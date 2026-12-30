/** 🚦 Runs the complete candidate benchmark and publishes its proof only after a pinned recheck. */
import { createHash } from "node:crypto";
import { spawn } from "node:child_process";
import { link, mkdir, readFile, realpath, unlink, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { readSealedBimPagesCandidateV1 } from "./pages-install.ts";
import { verifyPagesBrowserProofV1 } from "./bim-acceptance-runner.mjs";
import { verifyPagesSuiteEvidenceV1 } from "./bim-pages-visual-verdict.mjs";
import { bimSpeedProofV1, checkBimSpeedReportV1, verifyBimSpeedProofV1 } from "./bim-speed-proof.ts";
import { captureBrowserSuiteV1 } from "./bim-browser-suite.mjs";
import { withVerifiedCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const ticket = dirname(fileURLToPath(import.meta.url));
const sha = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
const models = ["house", "office", "empty"] as const;
async function main(args: string[]) {
  const hasOrigin = args.length === 10 && args[8] === "--source-origin" && isAbsolute(args[9]!);
  if ((args.length !== 8 && !hasOrigin) || args[0] !== "--candidate" || args[2] !== "--browser-proof" || args[4] !== "--browser-proof-pin" || args[6] !== "--out") throw Error("Usage: --candidate <absolute> --browser-proof <absolute> --browser-proof-pin <sha256> --out <new absolute directory> [--source-origin <absolute>]");
  if (!isAbsolute(args[1]!) || !isAbsolute(args[3]!) || !isAbsolute(args[7]!) || !/^[a-f0-9]{64}$/u.test(args[5]!)) throw Error("Invalid paths or proof pin");
  const sourceOrigin = await realpath(hasOrigin ? args[9]! : process.cwd());
  const candidate = await realpath(args[1]!);
  const proofBytes = await readFile(args[3]!);
  const parsed = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(proofBytes));
  const browser = verifyPagesBrowserProofV1(proofBytes, args[5], parsed);
  const identity = { candidateSha256: browser.candidateSha256, releaseSha256: browser.releaseSha256, componentSha256: browser.componentSha256, sourceCut: browser.sourceCut, provenanceSha256: browser.provenanceSha256, suiteSha256: browser.suiteSha256 };
  const out = resolve(args[7]!); const location = relative(ticket, join(await realpath(dirname(out)), out.split(/[/\\]/u).at(-1)!));
  if (!location || location.startsWith("..") || isAbsolute(location)) throw Error("Output must be a new directory inside the ticket");
  const controller = new AbortController(); const abort = () => controller.abort();
  process.once("SIGINT", abort); process.once("SIGTERM", abort);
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
  try {
    const { signal } = controller;
    await verifyPagesSuiteEvidenceV1(dirname(args[3]!), browser.suiteSha256, signal);
    await verifyCandidate();
    await withVerifiedCheckoutSnapshotV1({ workspace: sourceOrigin, digest: browser.sourceCut, signal, immutableFiles: true }, async held => {
      const suite = await captureBrowserSuiteV1({ folder: join(ticket, "🗑️generated"), sourceRoot: held.root, signal });
      try {
        if (suite.digest !== browser.suiteSha256) throw Error("Captured speed suite differs from browser acceptance");
        const { serveCompactCandidateV1 } = await import(pathToFileURL(join(suite.root, "site", "compact-host.mjs")).href);
        await mkdir(out);
        const host = await serveCompactCandidateV1(candidate, identity.candidateSha256, signal);
        try {
          for (const model of models) {
            signal.throwIfAborted();
            await suite.verify();
            const path = join(out, model + ".json");
            const child = spawn("repo", ["tools", "exec", "--light", "bun", "--", join(suite.root, "bim-editor-speed.ts"), "--url", host.origin, "--model", model, "--out", path], { cwd: process.cwd(), env: { ...process.env, SEMIO_LANGUAGE: "en", BIM_SOURCE_ROOT: held.root }, stdio: "inherit", signal });
            const status = await new Promise<number>((done, reject) => { child.once("error", reject); child.once("close", code => done(code ?? 1)); });
            if (status !== 0) throw Error("Speed execution failed: " + model);
            checkBimSpeedReportV1(JSON.parse(await readFile(path, "utf8")), model);
          }
          await suite.verify();
        } finally { await host.close(); }
      } finally { await suite.close(); }
    });
    signal.throwIfAborted(); await verifyCandidate();
    const hashes = Object.fromEntries(await Promise.all(models.map(async model => [model, sha(await readFile(join(out, model + ".json")))])));
    const bytes = Buffer.from(JSON.stringify(bimSpeedProofV1(identity, hashes), null, 2) + "\n");
    await verifyBimSpeedProofV1(bytes, identity, out);
    controller.signal.throwIfAborted();
    const staging = join(out, ".pages-speed-proof.tmp");
    await writeFile(staging, bytes, { flag: "wx" });
    try { controller.signal.throwIfAborted(); await link(staging, join(out, "pages-speed-proof.json")); } finally { await unlink(staging); }
    console.log("Speed proof: " + join(out, "pages-speed-proof.json"));
  } finally { process.off("SIGINT", abort); process.off("SIGTERM", abort); }
}
if (import.meta.main) await main(process.argv.slice(2));
