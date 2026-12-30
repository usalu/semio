import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, realpath, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { admitCandidateComponents } from "../candidate-components.ts";
import { checkPagesSizeV1 } from "./pages-size.ts";
import { serveFlowSiteV1 } from "./serve.ts";
import { installedFirefoxExecutableV1, withNativeFirefoxV1 } from "./firefox-native.ts";
import { firefoxFirstVisitV1 } from "./firefox-first-visit.ts";

const [folder, executable = installedFirefoxExecutableV1()] = process.argv.slice(2);
if (!folder) throw new Error("Provide the published candidate folder and optionally an installed Firefox executable");
const workspace = process.cwd();
const generated = resolve(import.meta.dir, "../🗑️generated");
const { SITE_MANIFEST, readSitePromotionCandidateV1 } = await import(join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts"));
const { default: fixture } = await import(join(workspace, "🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🧫️fixtures/🌊️flow/🔣️.json"));
const { default: primitive } = await import(join(workspace, "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🔤️primitive/🌐️translations/🔣️.json"));
const { contentHostsDe, contentHostsEn } = await import(join(workspace, "🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts"));
const candidate = await realpath(folder), manifest = join(candidate,SITE_MANIFEST);
const receipt = async () => createHash("sha256").update(await readFile(manifest)).digest("hex");
const receiptSha256 = await receipt(), checked = await readSitePromotionCandidateV1(candidate,receiptSha256);
if (!checkPagesSizeV1(checked.files,(await readFile(manifest)).byteLength).ok) throw new Error("Candidate exceeds GitHub Pages or Git size limits");
const parent = join(generated,"acceptance");
await mkdir(parent,{recursive:true});
const report = await mkdtemp(join(parent,`firefox-native-${checked.release}-`));
const files = new Map<string,string>(checked.files.map(({path,sha256}:{path:string;sha256:string})=>[path,sha256]));
const server = await serveFlowSiteV1(candidate,0,files);
const cases: Record<string,unknown>[] = [];
try {
  const componentDescriptors = await admitCandidateComponents(server.origin,checked.release,files);
  for (const language of ["en","de"] as const) {
    const locale = language === "en" ? "en-US" : "de-DE";
    const entry: Record<string,unknown> = {language};
    cases.push(entry);
    try {
      await withNativeFirefoxV1(generated,executable,async ({command,socket,version})=>{
        entry.version=version;
        const {context}=await command<{context:string}>("browsingContext.create",{type:"tab"});
        await command("emulation.setLocaleOverride",{contexts:[context],locale});
        const issues: string[]=[];
        entry.issues=issues;
        socket.addEventListener("message",event=>{
          const message=JSON.parse(String(event.data));
          if (message.type!=="event") return;
          const {method,params}=message;
          if (method==="log.entryAdded" && params.level==="error") issues.push(params.text);
          const url=params.request?.url;
          if (typeof url !== "string" || !url.startsWith(server.origin.href)) return;
          if (method==="network.responseCompleted" && params.response.status>=400) issues.push(`${params.response.status} ${url}`);
          if (method==="network.fetchError" && params.errorText!=="NS_BINDING_ABORTED") issues.push(`${params.errorText} ${url}`);
        });
        await command("session.subscribe",{events:["log.entryAdded","network.responseCompleted","network.fetchError"],contexts:[context]});
        const text=(language==="en"?contentHostsEn:contentHostsDe).nodeGraph;
        const {operator,input,output,value}=fixture.firstVisit;
        const channels=primitive[operator].channels;
        let failure: unknown;
        try {
          entry.result=await firefoxFirstVisitV1(command,context,server.origin,{
            surface:fixture.surface,locale,operator,inputName:text.editInput.label.normal.replace("{{name}}",channels[input][language]),
            resultLabel:text.result.label.normal,outputLabel:channels[output][language],value,
          });
        } catch (error) { failure=error; }
        const {data}=await command<{data:string}>("browsingContext.captureScreenshot",{context});
        await writeFile(join(report,`${language}.png`),Buffer.from(data,"base64"));
        if (failure) throw failure;
        if (issues.length) throw new Error(`${issues.length} site or application errors`);
      });
      entry.status="passed";
    } catch (error) { entry.status="failed"; entry.error=String(error); }
    console.log(language,entry.status,entry.error??"");
  }
  const receiptUnchanged=await receipt()===receiptSha256;
  const passed=receiptUnchanged && cases.every(entry=>entry.status==="passed");
  await writeFile(join(report,"report.json"),JSON.stringify({kind:"firefox-native-first-visit",candidate,release:checked.release,receiptSha256,receiptUnchanged,componentDescriptors,cases,passed},null,2)+"\n");
  console.log(join(report,"report.json"));
  if (!passed) process.exitCode=1;
} finally { await server.close(); }
