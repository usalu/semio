/** 🧪 Exercises interrupted Pages publication against authenticated standalone assets. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import cases from "./ifc-pages-stage-journal-cases.json";
import schema from "./ifc-pages-stage-journal-cases.schema.json";
import {createHash} from "node:crypto";
import {mkdir,mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {preparePagesJournal,resumePagesJournal} from "./ifc-pages-stage-journal.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const generated = resolve(import.meta.dirname,"🗑️generated");
const [partial,switched] = cases.recoveries;
const phasePin = (name:string) => name === "prior" ? priorPin : nextPin;
const digest = (bytes:Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");

function authoredRelease({ id, chunk, app, wall }: (typeof cases.releases)[number]) {
  const sources = new Map<string,string>([
    [".nojekyll",""], ["404.html","<p>Journal fixture</p>"], ["CNAME","ifc.semio-tech.com\n"],
    ["app.js",app], ["edition-worker.js",`import "./${chunk}";\n`], [chunk,`export const release = "${id}";\n`],
    ["loader.js",'navigator.serviceWorker.register("./offline.js");\n'], ["wall.ifc",wall],
  ]);
  const worker = createHash("sha256");
  for (const path of [chunk,"edition-worker.js"].sort()) worker.update(path).update(new Uint8Array([0])).update(sources.get(path)!);
  const workerVersion = worker.digest("hex").slice(0,16);
  const short = (path:string) => digest(sources.get(path)!).slice(0,16);
  sources.set("index.html",`<!doctype html><html data-ifc-worker-version="${workerVersion}" data-ifc-sample-version="${short("wall.ifc")}"><script type="module" src="./loader.js?v=${short("loader.js")}"></script></html>\n`);
  const versions = new Map([["app.js",short("app.js")],["loader.js",short("loader.js")],["wall.ifc",short("wall.ifc")],["edition-worker.js",workerVersion]]);
  const rows = [...sources].filter(([path]) => path === "index.html" || path === "wall.ifc" || path.endsWith(".js"))
    .map(([path,body]) => ({ path, sha256:digest(body), bytes:Buffer.byteLength(body), version:versions.get(path) }))
    .sort((a,b) => a.path < b.path ? -1 : 1);
  const roster = JSON.stringify(rows);
  sources.set("offline.js",`const IFC_OFFLINE_ASSETS=${roster};\nconst IFC_OFFLINE_VERSION="${digest(roster)}";\n`);
  const assets = new Map([...sources].map(([path,body]) => [path,Buffer.from(body)] as const));
  const manifest = JSON.stringify({ version:1, build:"ifc-proof-of-concept", files:[...assets]
    .map(([path,body]) => ({ path, bytes:body.length, sha256:digest(body) })) }) + "\n";
  return { assets, manifest, pin:digest(manifest) };
}

const prior = authoredRelease(cases.releases[0]!);
const next = authoredRelease(cases.releases[1]!);
const { pin:priorPin } = prior, { pin:nextPin } = next;

async function keepRelease(root:string, release:ReturnType<typeof authoredRelease>) {
  await mkdir(root);
  for (const [path,body] of release.assets) await writeFile(join(root,path),body);
  await writeFile(join(root,".ifc-poc.json"),release.manifest);
}

async function virtual(test:(scope:Awaited<ReturnType<typeof preparePagesJournal>>)=>Promise<void>){
 await mkdir(generated,{recursive:true});
 const base=await mkdtemp(join(generated,"stage-journal-"));
 try{
  const checkout=join(base,"pages"),candidate=join(base,"next-site");
  await keepRelease(checkout,prior);
  await keepRelease(candidate,next);
  await mkdir(join(checkout,".git"));
  await writeFile(join(checkout,"README.md"),"user-owned");
  await test(await preparePagesJournal({checkout,candidate,journal:join(base,"recovery"),priorPin,nextPin}));
 }finally{await rm(base,{recursive:true,force:true});}
}

test("a fresh owner resumes a partially replaced site and preserves user files",()=>virtual(async scope=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const {checkout}=scope;
 await expect(resumePagesJournal(scope,nextPin,({phase})=>{
  if(phase===partial!.phase)throw Error("test stopped mid-publication");
 })).rejects.toThrow("test stopped");
 expect(digest(await readFile(join(checkout,".ifc-poc.json")))).toBe(phasePin(partial!.manifestAfterStop));
 for(const entry of ["index.html","app.js","loader.js","offline.js"])expect((await readFile(join(checkout,entry))).length).toBeGreaterThan(0);
 expect((await resumePagesJournal({...scope},phasePin(partial!.resume))).pin).toBe(nextPin);
 expect((await readPinnedStandaloneIfcSite(checkout,nextPin)).size).toBe(10);
 expect(await readFile(join(checkout,"README.md"),"utf8")).toBe("user-owned");
 expect((await resumePagesJournal({...scope},nextPin)).changed).toBe(0);
}));

test("the old site can be restored after the manifest switch and before cleanup",()=>virtual(async scope=>{
 await expect(resumePagesJournal(scope,nextPin,({phase})=>{
  if(phase===switched!.phase)throw Error("test stopped after manifest");
 })).rejects.toThrow("test stopped");
 expect(digest(await readFile(join(scope.checkout,".ifc-poc.json")))).toBe(phasePin(switched!.manifestAfterStop));
 expect((await resumePagesJournal(scope,phasePin(switched!.resume))).pin).toBe(priorPin);
 expect((await readPinnedStandaloneIfcSite(scope.checkout,priorPin)).size).toBe(10);
}));

test("unowned live bytes or changed journal metadata stop all writes",()=>virtual(async scope=>{
 const live=join(scope.checkout,"app.js"),html=join(scope.checkout,"index.html");
 const before=await readFile(html);
 await writeFile(live,"external edit");
 await expect(resumePagesJournal(scope,nextPin)).rejects.toThrow(/unowned/);
 expect(await readFile(live,"utf8")).toBe("external edit");
 expect(await readFile(html)).toEqual(before);
 await expect(resumePagesJournal({...scope,pin:"0".repeat(64)},nextPin)).rejects.toThrow(/journal/);
 expect(await readFile(html)).toEqual(before);
}));

test("an abruptly exited managed process can resume from disk in a fresh process",()=>virtual(async scope=>{
 const module=resolve(import.meta.dirname,"ifc-pages-stage-journal.ts");
 const run=(stop:boolean)=>Bun.spawn(["repo","tools","exec","--light","bun","--","-e",
  'const [file,scope,pin,stop,code]=process.argv.slice(1);const {resumePagesJournal}=await import(file);await resumePagesJournal(JSON.parse(scope),pin,step=>{if(stop==="true"&&step.phase==="asset")process.exit(Number(code));});',
  module,JSON.stringify(scope),nextPin,String(stop),String(cases.exitAfterAsset)],{stdout:"ignore",stderr:"pipe"});
 const interrupted=run(true);
 expect(await interrupted.exited).toBe(cases.exitAfterAsset);
 expect(digest(await readFile(join(scope.checkout,".ifc-poc.json")))).toBe(priorPin);
 const successor=run(false);
 expect(await successor.exited).toBe(0);
 expect((await readPinnedStandaloneIfcSite(scope.checkout,nextPin)).size).toBe(10);
}));

test("a partial owned temporary write is retried and an unowned temporary keeps its bytes",()=>virtual(async scope=>{
 const priorNames=prior.assets.keys();
 const nextAssets=next.assets;
 const names=[...new Set([...priorNames,...nextAssets.keys(),".ifc-poc.json"])].sort();
 const index=names.indexOf("app.js"),temp=join(scope.checkout,".ifc-pub-"+scope.pin.slice(0,12)+"-"+index);
 const source=nextAssets.get("app.js")!;
 await writeFile(temp,source.subarray(0,cases.partialBytes));
 expect((await resumePagesJournal(scope,nextPin)).pin).toBe(nextPin);
 expect(await Bun.file(temp).exists()).toBe(false);
 await writeFile(temp,cases.foreignBytes);
 await expect(resumePagesJournal(scope,priorPin)).rejects.toThrow(/unowned temporary/);
 expect(await readFile(temp,"utf8")).toBe(cases.foreignBytes);
 expect(digest(await readFile(join(scope.checkout,".ifc-poc.json")))).toBe(nextPin);
}));
