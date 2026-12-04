import {existsSync, mkdirSync, readFileSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";

const [native, retained, area, mode] = process.argv.slice(2);
if (!native || !retained || !area) throw Error("Expected both frontends and the owned proof directory");
const domain = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units";
const fixture = JSON.parse(readFileSync(join(domain,"📓️tex/🏃️execution/🧪️tests/🔣️.json"),"utf8"));
const {unitTargetNameV1} = await import(join(process.cwd(),domain,"🏗️emit/🟦️.ts"));
const root = join(area,"source"), specs = join(area,"spec");
const put = (path: string, text: string) => {mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
for (const [name,text] of Object.entries(fixture.files)) put(join(root,name),String(text));
put(join(root,"notes/base.aux"),"protected worktree sentinel");
const env = {...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1",SEMIO_SOURCE_SNAPSHOT_MODE:"off"};

async function command(executable: string, args: string[], name: string) {
  const start = performance.now(), child = Bun.spawn([executable,...args], {
    env:{...env,SEMIO_TOOL_REPO:executable},stdout:"pipe",stderr:"pipe",timeout:360_000,
  });
  const [code, output, error] = await Promise.all([child.exited, new Response(child.stdout).text(), new Response(child.stderr).text()]);
  put(join(area,name+".log"),error);
  return {code, output, error, milliseconds:Math.round(performance.now()-start)};
}

if (mode === "pin" || mode === "cancel") {
  const toolchain = JSON.parse(readFileSync("🧰️framework/🛍️products/📓️print/🔨️modules/🖨️tectonic-template-compilation/🔧️toolchain/🔣️.json","utf8"));
  const unit = {id:"tex:notes/base", language:"tex", kind:"document", label:"notes/base.tex", sources:["notes/base.tex"], inputs:[],
    dependencies:[], externals:[], interface:{kind:"tex-aux"}, outputs:["base.pdf"], toolchain:{id:"Tectonic "+(mode==="pin"?"0.0.0":toolchain.version),parts:[]},
    action:{argv:["tectonic","-X","compile","notes/base.tex","--outdir","{out}","--keep-intermediates","--keep-logs"],env:{SOURCE_DATE_EPOCH:"0",FORCE_SOURCE_DATE:"1",SEMIO_TEX_STEM:"base"}}};
  const spec = join(specs,mode+".json"), receipts = join(area,mode+"-receipts");
  put(spec,JSON.stringify(unit));
  const args = ["units","exec","--spec",spec,"--root",root,"--out-root",receipts];
  if (mode === "pin") {
    const result = await command(native,args,"pin");
    if (result.code !== 2 || !result.error.includes("units.native-tex-exec.pinned-tool") || result.error.includes("registered-tool") || result.output || existsSync(receipts)) throw Error(result.error);
    console.log(JSON.stringify({proof:"pinned-version-refusal",...result}));
  } else {
    const child = Bun.spawn([native,...args],{env:{...env,SEMIO_TOOL_REPO:native},stdout:"pipe",stderr:"pipe",timeout:20_000});
    const output = new Response(child.stdout).text(), decoder = new TextDecoder();
    let error = "", interrupted = 0;
    for await (const chunk of child.stderr) {
      error += decoder.decode(chunk,{stream:true});
      if (!interrupted && error.includes("units.native-tex-exec.registered-tool")) {
        interrupted = performance.now();
        child.kill("SIGINT");
      }
    }
    const code = await child.exited, milliseconds = Math.round(performance.now()-interrupted);
    put(join(area,"cancel.log"),error);
    if (code !== 130 || !interrupted || await output || existsSync(receipts)) throw Error(error);
    console.log(JSON.stringify({proof:"cancellation",code,milliseconds}));
  }
  process.exit(0);
}

const plan = await command(native,["units","plan","--for=tex","--json","--root",root],"plan");
if (plan.code !== 0) throw Error(plan.error);
const units = JSON.parse(plan.output).units;
if (JSON.stringify(units.map((unit: {id:string})=>unit.id)) !== JSON.stringify(fixture.documents)) throw Error(plan.output);
for (const unit of units) put(join(specs,unitTargetNameV1(unit.id)+".json"),JSON.stringify(unit));
const canonical = new Map<string,string>();
for (const [label,executable] of [["retained",retained],["native",native]] as const) {
  const receipts = join(area,label);
  for (const unit of units) {
    const name=unitTargetNameV1(unit.id);
    const result=await command(executable,["units","exec","--spec",join(specs,name+".json"),"--root",root,"--out-root",receipts],label+"-"+name);
    if(result.code!==0||result.error.includes("units.native-tex-exec.served")!==(label==="native"))throw Error(result.error.slice(-7000));
    const interfaceBytes=readFileSync(join(receipts,name,"iface.json"),"utf8"), outputBytes=readFileSync(join(receipts,name,"out.json"),"utf8");
    if (!JSON.parse(outputBytes).ok || (unit.id===fixture.documents[0] && !JSON.parse(interfaceBytes).artifact.includes("\\newlabel{base}"))) throw Error(interfaceBytes + outputBytes);
    const key=interfaceBytes+outputBytes, prior=canonical.get(unit.id);
    if (prior!==undefined && key!==prior) throw Error("Receipt parity failed for " + unit.id);
    canonical.set(unit.id,key);
    console.log(JSON.stringify({label,unit:unit.id,milliseconds:result.milliseconds,output:JSON.parse(outputBytes).outputs}));
  }
}
if(readFileSync(join(root,"notes/base.aux"),"utf8")!=="protected worktree sentinel")throw Error("A TeX action rewrote a workspace auxiliary file");
