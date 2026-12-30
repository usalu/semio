import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import vectors from "./snapshot-output-mode-vectors.json" with {type:"json"};
import {snapshotSourcePlanV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🎯️source/🟦️.ts";
const mode=new Ajv().compile({enum:["prototype","release"]});
const files:Record<string,string>={
 "📋️build-owners.json":JSON.stringify({owners:[{name:"example",root:"app",manifest:"app/project.json"}]}),
 "app/project.json":JSON.stringify({targets:{build:{outputs:["{workspaceRoot}/cache/{options.env.SEMIO_BUILD_MODE}/repo"]}}}),
};
for(const vector of vectors)test("snapshot output uses selected "+vector.configuration,()=>{
 expect(mode(vector.configuration)).toBe(true);
 const db=new Database(":memory:");const oracle=db.query("select ?1 || ?2 || ?3 as path").get("cache/",vector.configuration,"/repo") as {path:string};db.close();
 expect(oracle.path).toBe(vector.expected);
 const plan=snapshotSourcePlanV1({root:"/checkout",operation:["run","example:build","--configuration="+vector.configuration],choice:"snapshot",environment:{}},path=>files[path.replace("/checkout/","")]);
 expect(plan?.outputs).toEqual([vector.expected]);
});

for(const configuration of ["../escape","release/../../escape","*",""])test("snapshot output rejects unsafe mode "+configuration,()=>{
 expect(mode(configuration)).toBe(false);
 expect(()=>snapshotSourcePlanV1({root:"/checkout",operation:["run","example:build","--configuration="+configuration],choice:"snapshot",environment:{}},path=>files[path.replace("/checkout/","")])).toThrow();
});

test("conflicting selected and inherited modes are refused",()=>{
 expect(()=>snapshotSourcePlanV1({root:"/checkout",operation:["run","example:build","--configuration=release"],choice:"snapshot",environment:{SEMIO_BUILD_MODE:"prototype"}},path=>files[path.replace("/checkout/","")])).toThrow();
});

test("an unconfigured target uses the owned prototype default",()=>{
 const plan=snapshotSourcePlanV1({root:"/checkout",operation:["run","example:build"],choice:"snapshot",environment:{}},path=>files[path.replace("/checkout/","")]);
 expect(plan?.outputs).toEqual(["cache/prototype/repo"]);
});

test("a target suffix selects its release output",()=>{
 const plan=snapshotSourcePlanV1({root:"/checkout",operation:["run","example:build:release"],choice:"snapshot",environment:{}},path=>files[path.replace("/checkout/","")]);
 expect(plan?.outputs).toEqual(["cache/release/repo"]);
});

test("conflicting flags and unrelated output patterns are refused",()=>{
 const read=(path:string)=>files[path.replace("/checkout/","")];
 expect(()=>snapshotSourcePlanV1({root:"/checkout",operation:["run","example:build","--configuration=release","-c=prototype"],choice:"snapshot",environment:{}},read)).toThrow();
 const other={...files,"app/project.json":JSON.stringify({targets:{build:{outputs:["{workspaceRoot}/cache/{options.env.HOME}/repo"]}}})};
 expect(()=>snapshotSourcePlanV1({root:"/checkout",operation:["run","example:build","--configuration=release"],choice:"snapshot",environment:{}},path=>other[path.replace("/checkout/","")])).toThrow();
});

test("a fixed release target rejects a conflicting prototype selection",()=>{
 const fixed={...files,"app/project.json":JSON.stringify({targets:{build:{metadata:{semio:{buildMode:{fixed:"release"}}},outputs:["{workspaceRoot}/cache/{options.env.SEMIO_BUILD_MODE}/repo"]}}})};
 const read=(path:string)=>fixed[path.replace("/checkout/","")];
 expect(snapshotSourcePlanV1({root:"/checkout",operation:["run","example:build"],choice:"snapshot",environment:{}},read)?.outputs).toEqual(["cache/release/repo"]);
 expect(()=>snapshotSourcePlanV1({root:"/checkout",operation:["run","example:build","-c=prototype"],choice:"snapshot",environment:{}},read)).toThrow();
});

test("the real repo release target publishes only its declared release artifacts",()=>{
 const plan=snapshotSourcePlanV1({root:process.cwd(),operation:["run","repo-mcp:build","--configuration=release"],choice:"snapshot",environment:{}});
 const base=".🧬semio/🦑️repo/⚡️cache/🗃️bin/release/repo/";
 expect(plan?.outputs).toEqual(["release-source.json","repo","repo-dispatch","repo-dispatch.exe","repo.exe"].map(name=>base+name).sort());
});

test("inherited release mode selects release outputs",()=>{
 const plan=snapshotSourcePlanV1({root:"/checkout",operation:["run","example:build"],choice:"snapshot",environment:{SEMIO_BUILD_MODE:"release"}},path=>files[path.replace("/checkout/","")]);
 expect(plan?.outputs).toEqual(["cache/release/repo"]);
});

test("literal outputs remain confined and unchanged",()=>{
 const literal={...files,"app/project.json":JSON.stringify({targets:{build:{outputs:["{projectRoot}/dist/file","{workspaceRoot}/out/file"]}}})};
 const plan=snapshotSourcePlanV1({root:"/checkout",operation:["run","example:build"],choice:"snapshot",environment:{}},path=>literal[path.replace("/checkout/","")]);
 expect(plan?.outputs).toEqual(["app/dist/file","out/file"]);
});

for(const option of ["-c","--configuration"])test("separate configuration option "+option+" selects release",()=>{
 const plan=snapshotSourcePlanV1({root:"/checkout",operation:["run","example:build",option,"release"],choice:"snapshot",environment:{}},path=>files[path.replace("/checkout/","")]);
 expect(plan?.outputs).toEqual(["cache/release/repo"]);
});

test("an authored release default is honored",()=>{
 const configured={...files,"app/project.json":JSON.stringify({targets:{build:{defaultConfiguration:"release",outputs:["{workspaceRoot}/cache/{options.env.SEMIO_BUILD_MODE}/repo"]}}})};
 const plan=snapshotSourcePlanV1({root:"/checkout",operation:["run","example:build"],choice:"snapshot",environment:{}},path=>configured[path.replace("/checkout/","")]);
 expect(plan?.outputs).toEqual(["cache/release/repo"]);
});
