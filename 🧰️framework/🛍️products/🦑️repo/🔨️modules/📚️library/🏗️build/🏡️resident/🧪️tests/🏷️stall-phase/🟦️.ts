/** 🏷️ Contract: a stall of a graph service start names the phase of the log, or the newest report of the service when it stands in a script report, never `?`.
 * @see ../../🚪️client/🛰️plan/🟨️.mjs */
import {afterAll,expect,test} from "bun:test";
import {appendFileSync,mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {bootPhaseLabelV1,requestPlanV1} from "../../🚪️client/🛰️plan/🟨️.mjs";
import {hostEndpointsV1} from "../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";

const base=mkdtempSync(join(process.platform==="win32"?process.env.TEMP??"C:\\Temp":"/tmp","ss-"));
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const environment=(name:string)=>{const dir=join(base,name);mkdirSync(dir,{recursive:true});return{...process.env,XDG_RUNTIME_DIR:dir,TMPDIR:dir,LOCALAPPDATA:dir} as Record<string,string>;};
const digest=(name:string)=>Buffer.from(name.padEnd(32,"x")).toString("hex").slice(0,64).padEnd(64,"0");

test("the stall of a start that stands in a script report names the report and not a question mark",async()=>{
 const env=environment("stall"),implementation=digest("stall-x"),runtime=hostEndpointsV1(implementation,env),notices:string[]=[];
 const error=await requestPlanV1({root:base,implementation,targets:["core:build"],agent:"a",language:"en",environment:env,stallStarts:{maximum:1,milliseconds:1},onProgress:frame=>{if(frame.message?.en)notices.push(frame.message.en);},hostPolicy:{startStallMilliseconds:150,startCeilingMilliseconds:20000,startTimeoutMilliseconds:20000,startPollMilliseconds:10,startLivenessMilliseconds:10},spawnService:()=>{mkdirSync(runtime.directory,{recursive:true});appendFileSync(runtime.log,"[repo] still working after 5 s; last phase started: source.served\n[script] build:implementation-source · Reading the sources of the build implementation\n");return{alive:()=>true};}}).then(()=>undefined,reason=>reason as any);
 expect(error.startup.phase).toBe("build:implementation-source · Reading the sources of the build implementation");
 const said=notices.find(text=>text.includes("made no progress"));expect(said).toContain("build:implementation-source");expect(said).not.toContain("phase ?");
},30000);

test("the label of a boot state is the phase, the activity, or none",()=>{
 expect(bootPhaseLabelV1(undefined)).toBeNull();
 expect(bootPhaseLabelV1({kind:"phase",phase:"source.served"})).toBe("source.served");
 expect(bootPhaseLabelV1({kind:"done",phase:"source.capture"})).toBe("source.capture");
 expect(bootPhaseLabelV1({kind:"activity",activity:"build:projects · Inferring"})).toBe("build:projects · Inferring");
});
