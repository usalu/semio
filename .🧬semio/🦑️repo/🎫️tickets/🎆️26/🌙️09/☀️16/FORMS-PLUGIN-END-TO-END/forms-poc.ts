/** 💨️ Packs the current successful Forms build into an isolated retained local POC. */
import { spawn } from "node:child_process";
import { mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { userInfo } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { playgroundReactOutputPath, playgroundReactPreviewOutputPath } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📍️output/🟦️.ts";
import { packStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";
import { publishStaticSite, type StaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import { verifyStaticSiteInputs } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🟦️.ts";
import { closeStaticSite, serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import sites from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json" with {type:"json"};
import { discoverJourneys, formsPreviewJourneyEnvironment, requirePassedJourneys } from "./publish-forms.ts";
import { copyVerifiedFullBuildV1, fullBuildWitnessV1 } from "./forms-full-build-proof.ts";

type Run = {id?:string; state?:string; exitCode?:number; command?:string};

function formsPocScope(output: string): "preview" | "release" {
  const line = output.split(/\r?\n/u).filter(value => /^Starting Forms static React (?:preview|build)$/u.test(value));
  if (line.length !== 1 || output.includes("Starting packed Forms Chromium acceptance and Pages staging")) throw Error("Forms build-only completion evidence required");
  return line[0] === "Starting Forms static React preview" ? "preview" : "release";
}

/** 📂 Selects the product slot proved by the accepted Forms build receipt. */
export function formsPocSource(root: string, output: string): string {
  const row = {variant: "forms"};
  return formsPocScope(output) === "preview" ? playgroundReactPreviewOutputPath(root, row, "release") : playgroundReactOutputPath(root, root, row, "release");
}
/** 🧾️ Accepts only the named successful build-only coordinator receipt. */
export function checkFormsPocBuildReceipt(id: string, row: Run, output = ""): boolean {
 if (!/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(id) || row.id !== id || !/current-forms-release\.ts(?:[\s"']|$)/u.test(row.command ?? "")) throw Error("Exact Forms build-only receipt required");
 if (row.state === "running") return false;
 if (row.state !== "finished" || row.exitCode !== 0) throw Error(`Forms build failed: ${id} (${row.state}, ${row.exitCode ?? "unknown"})`);
 if (formsPocScope(output) === "release") fullBuildWitnessV1(id,row,output);
 return true;
}

/** 🧪️ Runs exactly the two authentic localized POC journeys against a supplied origin. */
export async function runFormsPocSmoke(origin: string, work: string, signal: AbortSignal): Promise<void> {
 const root = resolve(import.meta.dir, "../../../../../../..");
   const smoke = async (result:string,args:string[]) => new Promise<void>((passed,failed)=>{
    const child=spawn("repo",["tools","exec","bun","--",join(import.meta.dir,"forms-journeys-run.ts"),origin,"--forbid-only","--project=chromium","--grep","forms .* smoke",...args],{cwd:root,signal:signal,stdio:"inherit",env:formsPreviewJourneyEnvironment(origin,{...process.env,PLAYWRIGHT_JSON_OUTPUT_FILE:result,FORMS_JOURNEY_OUTPUT:join(work,"results")})});
    child.once("error",failed);child.once("close",code=>code===0?passed():failed(Error(`Forms POC smoke failed (${code ?? "interrupted"})`)));
   });
   const listing=join(work,"discovery.json"),report=join(work,"report.json");
   await smoke(listing,["--list","--reporter=json"]);
   const required=discoverJourneys(JSON.parse(await readFile(listing,"utf8")));
   if(required.length!==2)throw Error(`Expected two bilingual Forms smoke cases, discovered ${required.length}`);
   await smoke(report,["--trace","retain-on-failure","--reporter=line,json"]);
   requirePassedJourneys(JSON.parse(await readFile(report,"utf8")),required);
}

if (import.meta.main) {
 const [id, ...extra] = process.argv.slice(2);
 if (!id || extra.length || !/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(id)) throw Error("Usage: forms-poc.ts <build-only run id>");
 const root = resolve(import.meta.dir, "../../../../../../..");
 const cancel = new AbortController();
 const stop = () => cancel.abort();
 process.once("SIGINT", stop); process.once("SIGTERM", stop);
 try {
  let reportAt = 0;
  let buildOutput = "";
  let buildWitness: string | undefined;
  while (true) {
   cancel.signal.throwIfAborted();
   const receipt = JSON.parse(await readFile(join(root,".cache/f/runs",id,"run.json"),"utf8")) as Run;
   const output = receipt.state === "running" ? "" : await readFile(join(root,".cache/f/runs",id,"output.log"),"utf8");
   if (checkFormsPocBuildReceipt(id, receipt, output)) {
    buildOutput = output;
    if (formsPocScope(output) === "release") buildWitness = fullBuildWitnessV1(id,receipt,output);
    break;
   }
   if (Date.now() >= reportAt) { console.log(`Waiting for Forms build: ${id}`); reportAt = Date.now()+30_000; }
   await delay(5000, undefined, {signal:cancel.signal});
  }
  const generated = join(import.meta.dir,"🗑️generated"); await mkdir(generated,{recursive:true});
  const work = await mkdtemp(join(generated,"p-")), packed = join(work,"b"), target = join(work,"v");
  const artifact = formsPocSource(root, buildOutput), source = buildWitness ? join(work,"a") : artifact;
  const site: StaticSite = sites.forms;
  console.log(`Retained POC files: ${work}`);
  if (buildWitness) await copyVerifiedFullBuildV1(artifact,source,buildWitness,cancel.signal);
  await verifyStaticSiteInputs(source,site.requiredFiles,cancel.signal);
  await packStaticSite({source,out:packed,documentStorage:site.documentStorage,versioned:site.versioned,signal:cancel.signal,notices:site.packages && {license:join(root,"LICENSE.md"),modules:join(root,"node_modules"),packages:site.packages},progress:({done,total})=>{if(done===total || done%100===0)console.log(`Pack ${done}/${total}`);}});
  await mkdir(join(target,".git"),{recursive:true});
  await writeFile(join(target,"CNAME"),site.host+"\n");
  const receipt = await publishStaticSite({source:packed,target,site,image:await readFile(join(root,site.image)),forbiddenWords:[userInfo().username],signal:cancel.signal});
  console.log(`Prepared isolated release ${receipt.release}`);
  const {server,origin} = await serveStaticSite(target);
  try {
   console.log(`Preview: ${origin}`);
   await runFormsPocSmoke(origin, work, cancel.signal);
   console.log(`Forms POC passed both languages: ${origin} (Ctrl-C to stop)`);
   if (!cancel.signal.aborted) await new Promise<void>(done=>cancel.signal.addEventListener("abort",()=>done(),{once:true}));
  } finally { await closeStaticSite(server); }
 } finally { process.removeListener("SIGINT",stop); process.removeListener("SIGTERM",stop); }
}
