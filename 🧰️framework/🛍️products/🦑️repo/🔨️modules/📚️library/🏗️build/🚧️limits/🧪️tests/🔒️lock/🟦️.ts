import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createRequire} from "node:module";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import fixture from "../🧫️fixtures/🔣️.json" with {type:"json"};
import {limitsCheckV1,limitsFormatV1,validateLimitsReportV1} from "../../🟦️.ts";
import {lockCheckV1,lockSatisfiesV1} from "../../🔒️lock/🟦️.ts";

type World=Readonly<{name:string;patch:Readonly<Record<string,string|null>>;manifests:readonly string[];expected:readonly (readonly [string,string])[]}>;
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-lock-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const build=(directory:string,patch:Readonly<Record<string,string|null>>)=>{
 const files:Record<string,string|null>={...fixture.base,...patch};
 for(const [file,text] of Object.entries(files)){if(text===null)continue;mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);}
};
const pairs=(findings:readonly {code:string;item:string}[])=>findings.map(one=>[one.code,one.item]).sort((a,b)=>a.join()<b.join()?-1:1);

test("every world of the table names exactly the entries that are missing or stale, with the real TOML reader of the runtime",()=>{
 for(const world of fixture.cases as unknown as readonly World[]){
  const directory=mkdtempSync(join(tmpdir(),"semio-lock-"));
  try{
   build(directory,world.patch);
   expect(pairs(lockCheckV1(directory,world.manifests)),world.name).toEqual([...world.expected].sort((a,b)=>a.join()<b.join()?-1:1) as never);
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
});

test("a requirement is satisfied exactly as an independent recomputation and the npm semver package say, over the whole table",()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-lock-py-"));
 try{
  writeFileSync(join(directory,"c.json"),JSON.stringify(fixture.semver));
  const run=spawnSync("python3",["-I",join(import.meta.dir,"..","🐍️rust.py"),"semver",join(directory,"c.json")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
  const expected=JSON.parse(run.stdout) as boolean[],npm=createRequire(import.meta.url)("semver") as {satisfies:(version:string,range:string)=>boolean};
  const toNpm=(requirement:string):string=>requirement.split(",").map(part=>part.trim()).map(part=>/^\d[\d.]*$/u.test(part)?"^"+part:part).join(" ");
  fixture.semver.forEach((one,at)=>{
   const label=`${one.version} against ${one.requirement}`;
   expect(lockSatisfiesV1(one.version,one.requirement),label).toBe(expected[at]!);
   if(one.requirement!=="not a version"&&/^\d+\.\d+\.\d+/u.test(one.version))expect(npm.satisfies(one.version,toNpm(one.requirement)),label).toBe(expected[at]!);
  });
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the check reads no network, writes nothing and reports through the limits report in both languages, naming file, item and the exact command",scratch(directory=>{
 build(directory,{"a/Cargo.toml":fixture.base["a/Cargo.toml"].replace('"0.2"','"0.3"')+'rand = "0.8"\n',"b/Cargo.toml":'[package\n'});
 const before=readFileSync(join(directory,"Cargo.lock"),"utf8");
 const report=limitsCheckV1(directory,["a/Cargo.toml","b/Cargo.toml"],{contract:null,telemetry:join(directory,"none")});
 expect(validateLimitsReportV1(report)).toEqual([]);
 expect(report.manifests).toBe(2);expect(report.counts.over).toBe(3);
 expect(report.rows.map(row=>row.kind==="lock"?[row.code,row.item]:[]).sort()).toEqual([["dependency","a -> rand"],["manifest","b/Cargo.toml"],["requirement","a -> libc"]]);
 const english=limitsFormatV1(report,"en").join("\n"),german=limitsFormatV1(report,"de").join("\n");
 expect(english).toContain("OVER a/Cargo.toml: a -> rand - a declares rand in [target.cfg(unix).dependencies] but Cargo.lock lists no such dependency for it. Fix: regenerate the lock with repo cargo --store=shared --configuration=prototype -- generate-lockfile --manifest-path ./Cargo.toml");
 expect(english).toContain("a requires libc 0.3 but Cargo.lock holds 0.2.150");
 expect(german).toContain("DARÜBER a/Cargo.toml: a -> rand - a deklariert rand in [target.cfg(unix).dependencies]");expect(german).toContain("das Manifest lässt sich nicht lesen");expect(german).not.toContain("Fix:");
 expect(readFileSync(join(directory,"Cargo.lock"),"utf8")).toBe(before);
}));
