import{afterAll,expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import vectors from "./🔣️.json" with {type:"json"};
import schema from "../🔣️.json" with {type:"json"};
import{runStoredGenerationV1,storedGenerationsV1}from"../🟨️.mjs";

/** 🧯️ Contract: a door whose live sealed modules cannot load still answers from the newest intact stored generation, says so in English and German, and answers 75 when none is intact.
 * @see ../🟨️.mjs */
const sha=(text:string)=>createHash("sha256").update(text).digest("hex"),roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const store=(names:readonly string[],broken:readonly string[]):Readonly<{root:string;digests:Record<string,string>}>=>{
 const root=mkdtempSync(join(tmpdir(),"semio-fallback-")),directory=join(root,...schema.properties.storeDirectory.const.split("/"),sha(schema.properties.doorEntry.const).slice(0,16)),digests:Record<string,string>={};roots.push(root);mkdirSync(directory,{recursive:true});
 const loader="loader",loaderDigest=sha(loader);writeFileSync(join(directory,loaderDigest+".loader.js"),loader);
 for(const name of names){const text="snapshot "+name;digests[name]=sha(text);writeFileSync(join(directory,digests[name]+".json"),broken.includes(name)?text+" torn":text);writeFileSync(join(directory,digests[name]+".seal.json"),JSON.stringify({loader:loaderDigest}));}
 const[current,...previous]=names.map(name=>digests[name]!);
 writeFileSync(join(directory,"current.json"),JSON.stringify({version:1,entry:schema.properties.doorEntry.const,digest:current,loader:loaderDigest,previous}));
 return{root,digests};
};
for(const vector of vectors.cases)test(vector.name,async()=>{
 const{root,digests}=store(vector.generations,vector.broken),said:string[]=[],ran:string[]=[];
 const exit=await runStoredGenerationV1({root,argv:["status"],environment:{},error:Error("missing export"),say:(text:string)=>{said.push(text);},spawnDoor:async({generation}:{generation:{digest:string}})=>{ran.push(generation.digest);return 0;}});
 if(vector.runs===null){expect(ran).toEqual([]);expect(exit).toBe(vector.exit!);expect(said.join("")).toContain("no stored generation is intact");expect(said.join("")).toContain("keine gespeicherte Generation ist intakt");return;}
 expect(ran).toEqual([digests[vector.runs]!]);expect(exit).toBe(0);expect(storedGenerationsV1(root)[0]!.rank).toBe(vector.rank!);
 expect(said.join("")).toContain(digests[vector.runs]!.slice(0,12));expect(said.join("")).toContain("missing export");expect(said.join("")).toContain("gespeicherte Generation");
});
test("a store of another entry is never used",()=>{
 const{root}=store(["c"],[]),directory=join(root,...schema.properties.storeDirectory.const.split("/"),sha(schema.properties.doorEntry.const).slice(0,16));
 writeFileSync(join(directory,"current.json"),JSON.stringify({entry:"other/🟦️.ts",digest:"x",loader:"y",previous:[]}));
 expect(storedGenerationsV1(root)).toEqual([]);
});
