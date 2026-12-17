/** 🧪️ Unknown-name refusal: unknown project and target names are refused from the catalogue alone, before any capacity or graph wait, with close matches in English and German; known and non-literal selectors pass. */
import {test,expect} from "bun:test";
import {closeBuildNamesV1,unknownBuildNamesV1,refuseUnknownBuildNamesV1} from "../🟦️.ts";

const catalogue={projects:["@semio-tech/framework-pack-json-core-rs","@semio-tech/repo-cli","@semio-tech/os-kernel"],targets:["build","test","typecheck","lint"]};
const oracleDistance=(a:string,b:string)=>{const row=Array.from({length:b.length+1},(_,index)=>index);for(let i=1;i<=a.length;i++){let diagonal=row[0]!;row[0]=i;for(let j=1;j<=b.length;j++){const above=row[j]!;row[j]=Math.min(above+1,row[j-1]!+1,diagonal+(a[i-1]===b[j-1]?0:1));diagonal=above;}}return row[b.length]!};

test("close matches rank by edit distance and omit distant names",()=>{
 expect(closeBuildNamesV1("typechek",catalogue.targets)).toEqual(["typecheck"]);
 expect(closeBuildNamesV1("@semio-tech/repo-cl",catalogue.projects)[0]).toBe("@semio-tech/repo-cli");
 expect(closeBuildNamesV1("zzzzzzzzzz",catalogue.targets)).toEqual([]);
 for(const name of ["tset","bild","lnt"])for(const near of closeBuildNamesV1(name,catalogue.targets))expect(oracleDistance(name,near)).toBeLessThanOrEqual(Math.min(4,Math.max(2,Math.floor(name.length/4))));
});

test("run, run-many and exec name checks",()=>{
 expect(unknownBuildNamesV1(["run","@semio-tech/repo-cli:build"],catalogue)).toEqual([]);
 expect(unknownBuildNamesV1(["run","@semio-tech/repo-cli:biuld"],catalogue)).toEqual([{kind:"target",name:"biuld",suggestions:["build"]}]);
 expect(unknownBuildNamesV1(["run","@semio-tech/repo-cl:build"],catalogue)).toEqual([{kind:"project",name:"@semio-tech/repo-cl",suggestions:["@semio-tech/repo-cli"]}]);
 expect(unknownBuildNamesV1(["run-many","--projects=@semio-tech/os-kernel,nope","--targets=test,tset"],catalogue).map(row=>row.name)).toEqual(["nope","tset"]);
 expect(unknownBuildNamesV1(["exec","-p","@semio-tech/os-kernel,@semio-tech/os-kernal"],catalogue).map(row=>row.name)).toEqual(["@semio-tech/os-kernal"]);
});

test("selectors that are not literal names and arguments after the separator are never refused",()=>{
 expect(unknownBuildNamesV1(["run-many","--projects=tag:scope:framework,@semio-tech/*","--targets=te*"],catalogue)).toEqual([]);
 expect(unknownBuildNamesV1(["run-many","--all","--targets=test"],catalogue)).toEqual([]);
 expect(unknownBuildNamesV1(["run","@semio-tech/repo-cli:build","--","nope:nope"],catalogue)).toEqual([]);
 expect(unknownBuildNamesV1(["show","projects"],catalogue)).toEqual([]);
});

test("a missing target catalogue checks only projects, and the refusal is bilingual with suggestions",()=>{
 expect(unknownBuildNamesV1(["run","@semio-tech/repo-cli:anything"],{projects:catalogue.projects})).toEqual([]);
 let message="";try{refuseUnknownBuildNamesV1(["run","@semio-tech/repo-cli:biuld"],catalogue)}catch(error){message=(error as Error).message}
 expect(message).toContain("Unknown target \"biuld\"");expect(message).toContain("Unbekanntes Ziel \"biuld\"");expect(message).toContain("build");
 expect(()=>refuseUnknownBuildNamesV1(["run","@semio-tech/repo-cli:test"],catalogue)).not.toThrow();
});

test("a target is checked against the targets its own project declares, only when that list is complete",()=>{
 const declared={"@semio-tech/repo-cli":{names:["build","test"],complete:true},"@semio-tech/os-kernel":{names:["build"],complete:false}};
 const withDeclared={projects:catalogue.projects,declared};
 expect(unknownBuildNamesV1(["run","@semio-tech/repo-cli:biuld"],withDeclared)).toEqual([{kind:"target",name:"biuld",suggestions:["build"]}]);
 expect(unknownBuildNamesV1(["run","@semio-tech/repo-cli:lint"],withDeclared).map(row=>row.name)).toEqual(["lint"]);
 expect(unknownBuildNamesV1(["run","@semio-tech/os-kernel:lint"],withDeclared)).toEqual([]);
 expect(unknownBuildNamesV1(["run-many","--projects=@semio-tech/repo-cli","--targets=test,tset"],withDeclared).map(row=>row.name)).toEqual(["tset"]);
 expect(unknownBuildNamesV1(["run-many","--projects=@semio-tech/repo-cli,@semio-tech/os-kernel","--targets=lint"],withDeclared)).toEqual([]);
});

test("the owner's declared targets come from one inference and agree with the independent manifest reading",async()=>{
 const {readFileSync}=await import("node:fs"),{join}=await import("node:path"),{withDeclaredTargetsV1,readBuildNameCatalogueV1}=await import("../🟦️.ts");
 const root=new URL("../".repeat(9),import.meta.url).pathname,base=readBuildNameCatalogueV1(root)!;
 const registry=JSON.parse(readFileSync(join(root,"📋️build-owners.json"),"utf8")) as {owners:{name:string;manifest:string}[]};
 const owner=registry.owners.find(row=>row.manifest.endsWith("project.json")&&Object.keys((JSON.parse(readFileSync(join(root,row.manifest),"utf8")) as {targets?:object}).targets??{}).length>0)!;
 const authored=Object.keys((JSON.parse(readFileSync(join(root,owner.manifest),"utf8")) as {targets:object}).targets);
 const result=await withDeclaredTargetsV1(root,["run",owner.name+":"+authored[0]],base);
 for(const name of authored)expect(result.declared?.[owner.name]?.names).toContain(name);
});
