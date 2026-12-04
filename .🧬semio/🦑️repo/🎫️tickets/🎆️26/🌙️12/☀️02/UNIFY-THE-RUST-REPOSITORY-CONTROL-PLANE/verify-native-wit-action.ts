import {mkdirSync, readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root = process.cwd(), [binary, area] = process.argv.slice(2);
if (!binary || !area) throw Error("Candidate binary and ticket work directory are required.");
const u = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units";
const source = join(root, "🧰️framework/🛍️products/💻️os/🧪️testing/🧩️jcoprobe/👽️guest/📦️packages/🦀️rust/🧬️schema");
const module = (name:string) => import(pathToFileURL(join(root,u,name)).href);
const {planWitUnitsV1} = await module("🕸️wit/🟦️.ts");
const {planUnitsV1,readUnitGraphV1,readUnitsPolicyV1} = await module("🕸️graph/🟦️.ts");
const {unitSpecsV1,unitTargetNameV1} = await module("🏗️emit/🟦️.ts");
const policy = readUnitsPolicyV1(JSON.parse(readFileSync(join(root,u,"🔣️.json"),"utf8")));
const files = (await Array.fromAsync(new Bun.Glob("*.wit").scan({cwd:source}))).sort();
const graph = readUnitGraphV1(planWitUnitsV1({files,read:path=>readFileSync(join(source,path),"utf8")},
  {policy,toolchain:"owned wit parser v1"}).graph);
mkdirSync(area,{recursive:true});
const spec = Object.entries(unitSpecsV1(planUnitsV1(graph),area))[0]! as [string,string];
writeFileSync(...spec);
const standalone = process.env.SEMIO_WIT_BENCH_STANDALONE === "1";
const samples:Record<string,number[]> = {native:[],retained:[]};
for (let index=0; index<3; index++) for (const [mode,worker] of [["native",undefined],["retained","off"]] as const) {
  const started=performance.now(), directory=join(area,mode);
  const env = {...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1",SEMIO_BUILD_WORKERS:worker};
  const entry=mode==="retained"&&standalone?[process.execPath,join(root,u,"⌨️command/📜️script.ts")]:[binary,"units"];
  const result=Bun.spawnSync([...entry,"exec","--spec",spec[0],"--root",source,"--out-root",directory],
    {cwd:root,env,stdout:"pipe",stderr:"pipe",timeout:60000});
  writeFileSync(join(area,mode+index+".log"),result.stderr.toString());
  if (result.exitCode!==0) throw Error(result.stdout.toString()+"\n"+result.stderr.toString());
  samples[mode]!.push(Math.round(performance.now()-started));
  if ((mode==="native")!==result.stderr.toString().includes("units.native-wit-exec.served")) throw Error("The measured route did not match.");
}
const name=unitTargetNameV1(graph.units[0]!.id);
for (const filename of ["out.json","iface.json"]) {
  const n=readFileSync(join(area,"native",name,filename),"utf8"), r=readFileSync(join(area,"retained",name,filename),"utf8");
  if(n!==r) throw Error("Public receipt differs: "+filename);
}
console.log(JSON.stringify({samples,standalone,unit:graph.units[0]!.id,byteParity:true}));
