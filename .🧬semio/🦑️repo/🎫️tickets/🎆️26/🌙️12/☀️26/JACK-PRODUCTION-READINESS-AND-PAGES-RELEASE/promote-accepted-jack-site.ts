import {readFullEditorTouchReportV1} from "./full-editor-touch-report.ts";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, mkdir, mkdtemp, open, readFile, realpath, writeFile } from "node:fs/promises";
import { basename, dirname, isAbsolute, join, resolve } from "node:path";
import { checkoutSnapshotProvesV1, withVerifiedCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {checkTouchReport} from "./fresh-editor-preflight";

export const pagesAcceptanceSteps = [
  "fresh-editor", "mounted-editor", "preview-wasm", "guide-chromium", "guide-firefox", "guide-webkit", "guide-chromium-offline",
] as const;
type PagesAcceptanceStep = typeof pagesAcceptanceSteps[number];

/** 🧷️ Keeps publication after every required acceptance step on the pinned candidate. */
export async function acceptExactPagesCandidate(
  verify: () => Promise<void>,
  run: (step: PagesAcceptanceStep) => Promise<void>,
  install: () => Promise<void>,
) {
  await verify();
  for (const step of pagesAcceptanceSteps) {
    await run(step);
    await verify();
  }
  await install();
}


const guidePath = "🏢️semio-tech/🔣️jack/🧪️tests/reference-cases.json";
const guideDigest = "62213471991de38055b3d92561ca057c38eee7de7b732f9b4d871b8acd9996f3";
const lspRoot = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🔨️modules/🧠️lsp";
const lspContractFiles = ["🔖️protocol/🔣️.json", "🧪️tests/🔖️protocol/🔣️.json"];
const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

type FreshTouchWitnessV1=Readonly<{attestation:string;attestationBytes:Buffer;touchReport:string;touchBytes:Buffer;editorTouchReport:string;editorTouchBytes:Buffer;site:string;siteId:string;manifestSha256:string}>;
/** 🧷️ Reads the unique fresh attestation and its exact touch evidence from the just-completed preflight. */
export async function readFreshTouchWitnessV1(log:string,expected:Readonly<{generated:string;site:string;siteId:string;manifestSha256:string}>):Promise<FreshTouchWitnessV1>{
 const matches=log.split(/\r?\n/u).flatMap(line=>{try{const value=JSON.parse(line);return value?.result==="passed"&&typeof value.attestation==="string"?[value.attestation as string]:[]}catch{return[]}});assert.equal(matches.length,1,"Expected one fresh preflight attestation");
 const generated=await realpath(expected.generated),attestation=matches[0]!;assert(isAbsolute(attestation));const parent=dirname(attestation);assert.equal(dirname(parent),generated);assert(basename(parent).startsWith("fresh-editor-preflight-"));assert.equal(basename(attestation),"attestation.json");assert.equal(await realpath(parent),parent);assert((await lstat(attestation)).isFile());assert.equal(await realpath(attestation),attestation);
 const attestationBytes=await readFile(attestation),a=JSON.parse(attestationBytes.toString("utf8"));assert.equal(a.schema,"semio.jack.fresh-editor-attestation/v1");assert.equal(a.site,expected.site);assert.equal(a.siteId,expected.siteId);assert.equal(a.touchManifestSha256,expected.manifestSha256);assert.match(a.touchReportSha256??"",/^[a-f0-9]{64}$/u);
 const touchReport=join(parent,"mobile-touch.json");assert.equal(a.touchReport,touchReport);assert((await lstat(touchReport)).isFile());assert.equal(await realpath(touchReport),touchReport);const touchBytes=await readFile(touchReport);assert.equal(digest(touchBytes),a.touchReportSha256,"Touch report hash differs");checkTouchReport(JSON.parse(touchBytes.toString("utf8")),expected.site,expected.siteId,expected.manifestSha256);
 const editorTouchReport=join(parent,"full-editor-touch.json");
 assert.equal(a.editorTouchReport,editorTouchReport);assert.match(a.editorTouchReportSha256??"",/^[a-f0-9]{64}$/u);
 const editorTouchBytes=await readFullEditorTouchReportV1(editorTouchReport,expected);
 assert.equal(digest(editorTouchBytes),a.editorTouchReportSha256,"Full-editor touch report hash differs");
 return Object.freeze({attestation,attestationBytes,touchReport,touchBytes,editorTouchReport,editorTouchBytes,...expected});
}
/** 🔁️ Refuses replacement or removal of the held acceptance witness. */
export async function recheckFreshTouchWitnessV1(witness:FreshTouchWitnessV1):Promise<void>{
 assert.equal(await realpath(witness.attestation),witness.attestation);assert.equal(await realpath(witness.touchReport),witness.touchReport);assert((await readFile(witness.attestation)).equals(witness.attestationBytes),"Fresh attestation changed");assert((await readFile(witness.touchReport)).equals(witness.touchBytes),"Touch report changed");checkTouchReport(JSON.parse(witness.touchBytes.toString("utf8")),witness.site,witness.siteId,witness.manifestSha256);
 const currentEditorTouch=await readFullEditorTouchReportV1(witness.editorTouchReport,witness);
 assert(currentEditorTouch.equals(witness.editorTouchBytes),"Full-editor touch report changed");
}

/** 📚️ Captures the accepted guide fixture and the proven LSP contract from the exact retained compiler source cut. */
export async function collectJackReleaseFixtures(workspace:string, checkout:string, sourceDigest:string, suppliedContract:string, stagedGuide:string, signal:AbortSignal) {
  const guide = await readFile(stagedGuide, {signal});
  assert.equal(digest(guide),guideDigest,"Guide fixture differs from the accepted query guide");
  const lsp = await withVerifiedCheckoutSnapshotV1({workspace,digest:sourceDigest,signal},async snapshot => {
    assert.equal(await realpath(checkout), await realpath(snapshot.root), "LSP contract checkout differs");
    const files = await Promise.all(lspContractFiles.map(async path => {
      const expected = await readFile(join(snapshot.root,lspRoot,path),{signal});
      const supplied = await readFile(join(suppliedContract,path),{signal});
      assert(supplied.equals(expected),"LSP contract differs from retained source: " + path);
      return [path,expected] as const;
    }));
    const proof = await checkoutSnapshotProvesV1(snapshot.root,files.map(([path,bytes])=>[lspRoot+"/"+path,digest(bytes)]));
    assert(proof.proved===files.length && proof.missing.length===0 && proof.differing.length===0,"The snapshot ledger does not prove the LSP contract");
    signal.throwIfAborted();
    return files;
  });
  return {guide,lsp};
}

async function main() {
  const [input, transpile, raw, snapshot, sourceRows, snapshotDigest, lspContract, pagesCheckout, ...extra] = process.argv.slice(2);
  assert(input && transpile && raw && snapshot && sourceRows && snapshotDigest && lspContract && pagesCheckout && extra.length === 0,
    "Pass the site, transpile receipt, raw component, descriptor checkout, component sources, source digest, LSP contract directory, and Pages checkout");
  assert.match(snapshotDigest, /^[a-f0-9]{64}$/u);
  const ticket = import.meta.dirname;
  const [site, transpilePath, rawPath, checkoutPath, sourcePath, contractInput] = await Promise.all([input, transpile, raw, snapshot, sourceRows, lspContract].map(path => realpath(resolve(path))));
  const target = await realpath(resolve(pagesCheckout));
  assert.notEqual(site, target);
  const file = join(site, "semio-site.json");
  const original = await readFile(file);
  const siteId = JSON.parse(original.toString("utf8")).site;
  assert.match(siteId, /^[a-f0-9]{16}$/u);
  const manifestPin = "--manifest-sha256=" + createHash("sha256").update(original).digest("hex");
  const out = await mkdtemp(join(ticket, "🗑️generated", "rel-"));
  const signal = new AbortController();
  const cancel = () => signal.abort();
  process.once("SIGINT", cancel);
  process.once("SIGTERM", cancel);
  const environment = { ...process.env, PLAYWRIGHT_BROWSERS_PATH: process.env.PLAYWRIGHT_BROWSERS_PATH
    ?? resolve(".🧬semio", "🦑️repo", "⚡️cache", "tools", "ms-playwright") };

  const guide = join(out,"reference-cases.json");
  const contract = join(out,"lsp");
  const commands: Record<PagesAcceptanceStep, string[]> = {
    "fresh-editor": ["fresh-editor-preflight.ts", site, transpilePath, rawPath, checkoutPath, sourcePath, snapshotDigest],
    "mounted-editor": ["full-editor-mount-gate.ts", site, siteId],
    "preview-wasm": ["release-wasm-gate.ts", site, siteId, contract, guide],
    "guide-chromium": ["language-guide-browser.ts", site, siteId, guide, "chromium"],
    "guide-firefox": ["language-guide-browser.ts", site, siteId, guide, "firefox"],
    "guide-webkit": ["language-guide-browser.ts", site, siteId, guide, "webkit"],
    "guide-chromium-offline": ["language-guide-browser.ts", site, siteId, guide, "chromium", "--offline"],
  };

  async function run([script, ...args]: string[], name: string) {
    signal.signal.throwIfAborted();
    const log = join(out, name + ".log");
    const file = await open(log, "wx");
    try {
      console.log("Running " + name + " for " + siteId + ".");
      const child = Bun.spawn(["repo", join(ticket, script!), ...args], {env:environment, stdin:"ignore", stdout:file.fd, stderr:file.fd, signal:signal.signal});
      assert.equal(await child.exited, 0, name + " failed. See " + log);
    } finally { await file.close(); }
    return log;
  }

  let proofs = 0;let freshWitness:FreshTouchWitnessV1|undefined;
  try {
    const source = await collectJackReleaseFixtures(process.cwd(),checkoutPath,snapshotDigest,contractInput,
      join(ticket,"🗑️generated","mm","tree",guidePath),signal.signal);
    const fixtures = new Map<string,Buffer>([[guide,source.guide],...source.lsp.map(([path,bytes])=>[join(contract,path),bytes] as const)]);
    for (const [path, bytes] of fixtures) {
      await mkdir(dirname(path),{recursive:true});
      await writeFile(path,bytes,{flag:"wx",signal:signal.signal});
    }
    await acceptExactPagesCandidate(
      async () => {
        for (const [path, bytes] of fixtures) assert(bytes.equals(await readFile(path,{signal:signal.signal})),path);
        await run(["stage-pages.ts", site, "--verify", manifestPin], "inventory-" + ++proofs);
        if(freshWitness)await recheckFreshTouchWitnessV1(freshWitness);
      },
      async step => {
        const log=await run(commands[step],step);
        if(step==="fresh-editor")freshWitness=await readFreshTouchWitnessV1(await readFile(log,"utf8"),{generated:join(ticket,"🗑️generated"),site,siteId,manifestSha256:digest(original)});
      },
      async () => {
        assert(freshWitness,"Fresh touch evidence missing");await recheckFreshTouchWitnessV1(freshWitness);
        await run(["stage-pages.ts", site, target, manifestPin], "pages-install");
        await run(["stage-pages.ts", target, "--verify", manifestPin], "pages-installed-inventory");
      },
    );
    console.log("Verified and staged Jack Pages site " + siteId + ". Evidence " + out);
  } finally {
    process.removeListener("SIGINT", cancel);
    process.removeListener("SIGTERM", cancel);
  }
}

if (import.meta.main) await main();
