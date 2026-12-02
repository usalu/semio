import {expect,test} from "bun:test";
import Ajv from "ajv";
import cases from "./🔣️.json";
import {osRunArgumentsV1,osWatchBundleV1} from "../🟦️.ts";
import {osRunnerArtifactV1} from "../👁️watch/🏗️build/🟦️.ts";
import artifacts from "./🔣️runner-artifacts.json";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";

test("the OS command forwards an explicit host policy or supplies its authored policy",()=>{
 const validate=new Ajv().compile({type:"array",items:{type:"object",required:["args","append"],additionalProperties:false,properties:{args:{type:"array",items:{type:"string"}},append:{type:"boolean"}}}});
 expect(validate(cases)).toBe(true);
 for(const row of cases)expect(osRunArgumentsV1(row.args,"policy.json")).toEqual(row.append?[...row.args,"--host-driver-policy","policy.json"]:row.args);
});

test("the authored runner policy satisfies the host driver schema",()=>{
 const root=fileURLToPath(new URL("../../../../../../💻️os/🔨️modules/",import.meta.url)),read=(path:string)=>JSON.parse(readFileSync(resolve(root,path),"utf8"));
 const schema=read("🔌️plugin/🖥️host/🔔️wake/📃️policy/🧬️schema/🔣️.json"),policy=read("🏃️run/🎚️config/🏛️host-driver-policy.json");
 expect(new Ajv({strict:true}).validate(schema,policy)).toBe(true);
});


test("watch selects the bundle without confusing option values and selects only the executable artifact",()=>{
 const cwd=process.cwd();expect(osWatchBundleV1(["--node","app","demo.studio","--watch","--host-driver-policy","policy.json"],cwd)).toBe(resolve(cwd,"demo.studio"));
 expect(()=>osWatchBundleV1(["--node"],cwd)).toThrow();expect(()=>osWatchBundleV1(["--unknown"],cwd)).toThrow();
 const nativePath=resolve(cwd,"semio-os-run.exe");
 expect(osRunnerArtifactV1({...artifacts[0],executable:nativePath})).toBe(nativePath);
 for(const row of artifacts.slice(1))expect(osRunnerArtifactV1(row)).toBeUndefined();
});
