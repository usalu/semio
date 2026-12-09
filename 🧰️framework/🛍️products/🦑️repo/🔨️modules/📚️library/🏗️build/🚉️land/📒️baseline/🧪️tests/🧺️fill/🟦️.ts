/** 🧺️ Contract: `repo land baseline` checks every test file of the suites tables on the live tree in chunks with progress, resumes where a cancelled run stopped, only counts on a dry run, and `--list` prints the live reds of the ledger in both languages and as JSON.
 * @see ../../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {landArgumentsV1,landOptionNamesV1} from "../../../🟦️.ts";
import {runLandCliV1} from "../../../⌨️command/🟦️.ts";
import {landBaselineFilesV1,runLandBaselineV1} from "../../⌨️command/🟦️.ts";
import {landBaselineV1,type LandBaselinePortV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";

const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const ajv=new Ajv({strict:false,allowUnionTypes:true}),compile=(name:string)=>ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:`#/definitions/${name}`}),inRepo=(name:string,value:unknown)=>validateJsonSchemaSubset({$ref:`#/definitions/${name}`},value,schema as never);
const scratch=(run:(root:string)=>void|Promise<void>)=>async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-fill-")),saved=process.env.SEMIO_MACHINE_STATE_DIRECTORY;delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 try{await run(root);}finally{if(saved!==undefined)process.env.SEMIO_MACHINE_STATE_DIRECTORY=saved;rmSync(root,{recursive:true,force:true});}
};
const FILES=["m/🧪️tests/a.ts","m/🧪️tests/b.ts","m/🧪️tests/c.ts","n/🧪️tests/d.ts","m/🧪️tests/e.ts"];
const world=(root:string)=>{for(const file of FILES){mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),"// "+file+"\n");}};
const reds:Record<string,string[]>={"m/🧪️tests/b.ts":["boom"],"n/🧪️tests/d.ts":[]};
const measuring=(root:string,ran:string[],now:()=>number=()=>1_800_000_000_000):LandBaselinePortV1=>landBaselineV1({root,now,tests:async request=>{ran.push(...request.files);return {passed:request.files.every(file=>reds[file]===undefined),lines:[],failures:request.files.filter(file=>reds[file]!==undefined).map(file=>({file,names:reds[file]!,detail:"d"}))};}});
const common=(root:string,port:LandBaselinePortV1,write:(text:string)=>void,notice:(line:string)=>void,extra:{json?:boolean;dryRun?:boolean;list?:boolean;language?:"en"|"de";signal?:AbortSignal}={})=>({list:extra.list??false,json:extra.json??false,dryRun:extra.dryRun??false,language:extra.language??"en",port,write,notice,...extra.signal?{signal:extra.signal}:{},cancelled:()=>Error("cancelled")});

test("the files of the suites tables are every discovered test file without the helpers of its table, checkout relative and sorted",()=>{
 const found=landBaselineFilesV1(checkout,directory=>directory.endsWith("🏗️build")?["z/🧪️tests/🟦️.ts","a/🧪️tests/🟦️.ts"]:[]);
 expect(found).toEqual(["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/a/🧪️tests/🟦️.ts","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/z/🧪️tests/🟦️.ts"]);
 const real=landBaselineFilesV1(checkout);
 expect(real.length).toBeGreaterThan(100);expect([...real]).toEqual([...real].sort());
 expect(real).toContain("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧪️tests/🟦️.ts");
});

test("a run checks every file in chunks with progress, a second run knows every firm verdict and runs only the file that crashed without a named test, and the summary satisfies its schema",scratch(async root=>{
 world(root);const ran:string[]=[],lines:string[]=[],out:string[]=[],port=measuring(root,ran);
 await runLandBaselineV1(root,common(root,port,text=>out.push(text),line=>lines.push(line),{json:true}),{files:()=>FILES,chunk:2});
 const summary=JSON.parse(out[0]!);
 expect(summary).toMatchObject({version:1,total:5,cached:0,passed:3,red:2,unknown:0});expect(summary.reds.map((red:{file:string})=>red.file)).toEqual(["m/🧪️tests/b.ts","n/🧪️tests/d.ts"]);
 expect(inRepo("Summary",summary)).toEqual([]);expect(compile("Summary")(summary)).toBe(true);expect(compile("Summary")({...summary,extra:1})).toBe(false);
 expect(ran).toEqual(FILES);expect(lines.filter(line=>line.includes("test file(s) checked")).map(line=>line.slice(0,26))).toEqual(["baseline: 2 of 5 test file","baseline: 4 of 5 test file","baseline: 5 of 5 test file"]);
 ran.length=0;out.length=0;
 await runLandBaselineV1(root,common(root,port,text=>out.push(text),()=>{},{json:true}),{files:()=>FILES,chunk:2});
 expect(ran).toEqual(["n/🧪️tests/d.ts"]);expect(JSON.parse(out[0]!)).toMatchObject({total:5,cached:4,passed:3,red:2});
}));

test("a cancelled run keeps the chunks it finished and the next run resumes with the remaining files only",scratch(async root=>{
 world(root);const ran:string[]=[],controller=new AbortController(),port=measuring(root,ran);
 await expect(runLandBaselineV1(root,common(root,port,()=>{},line=>{if(line.includes("2 of 5"))controller.abort();},{signal:controller.signal}),{files:()=>FILES,chunk:2})).rejects.toThrow("cancelled");
 expect(ran).toEqual(FILES.slice(0,2));
 ran.length=0;const out:string[]=[];
 await runLandBaselineV1(root,common(root,port,text=>out.push(text),()=>{}),{files:()=>FILES,chunk:2});
 expect(ran).toEqual(FILES.slice(2));expect(out[0]).toContain("5 test file(s): 3 green, 2 red, 0 without verdict, 2 already known");
}));

test("a dry run counts the files with a current verdict and runs nothing",scratch(async root=>{
 world(root);const ran:string[]=[],out:string[]=[],port=measuring(root,ran);
 await runLandBaselineV1(root,common(root,port,()=>{},()=>{}),{files:()=>FILES.slice(0,2),chunk:2});ran.length=0;
 await runLandBaselineV1(root,common(root,port,text=>out.push(text),()=>{},{dryRun:true,json:true}),{files:()=>FILES});
 const plan=JSON.parse(out[0]!);expect(plan).toEqual({version:1,total:5,cached:2,missing:3});expect(inRepo("Plan",plan)).toEqual([]);expect(compile("Plan")(plan)).toBe(true);expect(ran).toEqual([]);
 const german:string[]=[];await runLandBaselineV1(root,common(root,port,text=>german.push(text),()=>{},{dryRun:true,language:"de"}),{files:()=>FILES});
 expect(german[0]).toBe("Basislinie (Probelauf): 5 Testdatei(en), 2 mit aktuellem Urteil, 3 würden auf dem Live-Baum laufen");
}));

test("the list prints the live reds with their tests in both languages and as the ledger document, and drops a file whose inputs changed",scratch(async root=>{
 world(root);const out:string[]=[],port=measuring(root,[],()=>Date.UTC(2026,10,30,8,0));
 await runLandBaselineV1(root,common(root,port,()=>{},()=>{}),{files:()=>FILES,chunk:5});
 await runLandBaselineV1(root,common(root,port,text=>out.push(text),()=>{},{list:true}),{});
 expect(out[0]).toContain("2 test file(s) red on the live tree (ledger .cache/f/land-baseline/live-reds.json):");
 expect(out[0]).toContain("m/🧪️tests/b.ts: 1 failing test(s): boom (red since 2026-11-30 08:00)");expect(out[0]).toContain("n/🧪️tests/d.ts: fails without a named test (red since 2026-11-30 08:00)");
 await runLandBaselineV1(root,common(root,port,text=>out.push(text),()=>{},{list:true,language:"de"}),{});
 expect(out[1]).toContain("2 Testdatei(en) auf dem Live-Baum rot");expect(out[1]).toContain("(rot seit 2026-11-30 08:00)");
 await runLandBaselineV1(root,common(root,port,text=>out.push(text),()=>{},{list:true,json:true}),{});
 expect(inRepo("Ledger",JSON.parse(out[2]!))).toEqual([]);expect(JSON.parse(out[2]!).reds.length).toBe(2);
 writeFileSync(join(root,FILES[1]!),"// changed\n");
 await runLandBaselineV1(root,common(root,port,text=>out.push(text),()=>{},{list:true,json:true}),{});
 expect(JSON.parse(out[3]!).reds.map((red:{file:string})=>red.file)).toEqual(["n/🧪️tests/d.ts"]);
 rmSync(join(root,".cache"),{recursive:true,force:true});
 await runLandBaselineV1(root,common(root,port,text=>out.push(text),()=>{},{list:true}),{});
 expect(out[4]).toBe("no test file is red on the live tree according to the ledger .cache/f/land-baseline/live-reds.json");
}));

test("the command takes the baseline word and the list flag, hands the ports over and prints through the result channel",scratch(async root=>{
 expect(landArgumentsV1(["baseline","--list"])).toMatchObject({words:["baseline"],list:true});expect(landArgumentsV1(["baseline"]).list).toBe(false);expect(landOptionNamesV1().plain).toContain("--list");
 world(root);const ran:string[]=[],out:string[]=[],notes:string[]=[];
 const code=await runLandCliV1(root,["baseline","--json","--language","en"],{},text=>out.push(text),{notice:line=>notes.push(line),run:{baseline:measuring(root,ran)},baseline:{files:()=>FILES,chunk:3}});
 expect(code).toBe(0);expect(JSON.parse(out[0]!)).toMatchObject({total:5,red:2});expect(ran).toEqual(FILES);
 const listed=await runLandCliV1(root,["baseline","--list","--language","de"],{},text=>out.push(text),{notice:()=>{},run:{baseline:measuring(root,ran)}});
 expect(listed).toBe(0);expect(out[1]).toContain("Testdatei(en) auf dem Live-Baum rot");
 expect(await runLandCliV1(root,["baseline","extra","--language","en"],{},text=>out.push(text),{notice:line=>notes.push(line)})).toBe(2);
}));
