import { expect,test } from "bun:test";
import {Database} from "bun:sqlite";
import {mkdir,mkdtemp,rm} from "node:fs/promises";
import {join} from "node:path";
import {currentEditorArgsV1,requireCurrentEditorCutV1,requireEditorNativeTranscriptV1} from "./editor-release-source";
import rows from "./editor-native-cut.json" with {type:"json"};
const suites=["canvas","editor"];
for(const [name,runs,picker,accepted] of rows as [string,number[][],boolean,boolean][]){
 test(name,()=>{
  const db=new Database(":memory:");
  try{
   const expected=db.query("select count(*)=2 and ?2=1 and sum(value->>2)+sum(value->>3)=0 and min(value->>1)>0 and min((value->>0)=(value->>1))=1 as accepted from json_each(?1)").get(JSON.stringify(runs),+picker) as {accepted:number};
   expect(Boolean(expected.accepted)).toBe(accepted);
   const log=runs.flatMap(([running,passed,failed,filtered],i)=>[
    `     Running unittests src.rs (out/semio_framework_${suites[i]}-0123abcd.exe)`,
    `running ${running} tests`,
    ...(i===1&&picker?["test component::tests::pick_targets_reports_line_and_token ... ok"]:[]),
    `test result: ${failed?"FAILED":"ok"}. ${passed} passed; ${failed} failed; 0 ignored; 0 measured; ${filtered} filtered out; finished in 0.02s`
   ]).join("\n");
   const verify=()=>requireEditorNativeTranscriptV1(log);
   if(accepted)expect(verify).not.toThrow();else expect(verify).toThrow();
  }finally{db.close()}
 });
}

test("recovers independent library proof from one managed child",async()=>{
 const root=await mkdtemp(join(import.meta.dirname,"🗑️generated","ec-"));
 try{
  const ticket=join(root,"t"),overlay=join(root,"o");
  const parent="20261229T200000000Z-1-parent",child="20261229T200001000Z-2-cargoo";
  const args=currentEditorArgsV1(root,ticket),cargo=args.slice(args.indexOf("--")+1);
  const marker="[stage] cargo "+cargo.join(" ")+" in the overlay (store isolated, configuration prototype)";
  const childArgs=["tools","exec","--cwd",root,"cargo","--",...cargo];
  childArgs[childArgs.indexOf("--manifest-path")+1]=join(overlay,"🧰️framework/Cargo.toml");
  const record=async(id:string,command:string[],start:number,end:number,log:string)=>{
   const path=join(root,".cache","f","runs",id);
   await mkdir(path,{recursive:true});
   const abbreviated=new TextDecoder().decode(Buffer.from(["repo",...command].join(" ")).subarray(0,200),{stream:true});
   await Bun.write(join(path,"run.json"),JSON.stringify({id,command:abbreviated,state:"finished",exitCode:0,startedAtMs:start,finishedAtMs:end}));
   await Bun.write(join(path,"output.log"),log);
  };
  const log=["[stage] overlay "+overlay+" (built)",marker,"Run "+child+": output and log are kept on this machine in "+root].join("\n");
  const canvas="     Running unittests src.rs (out/semio_framework_canvas-a31be71b)\nrunning 1 test\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s";
  const editor="     Running unittests src.rs (out/semio_framework_editor-bbb3113d)\nrunning 1 test\ntest component::tests::pick_targets_reports_line_and_token ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s";
  await record(parent,args,1,5,log);
  await record(child,childArgs,2,4,canvas+"\n"+editor);
  await expect(requireCurrentEditorCutV1(root,ticket,parent)).resolves.toBeUndefined();
  await record(parent,args,1,5,log.replace(marker,marker.replace("--lib","--lib pick_targets_reports_line_and_token")));
  await expect(requireCurrentEditorCutV1(root,ticket,parent)).rejects.toThrow("Exact staged editor test arguments");
  await record(parent,args,1,5,log);
  await record(child,childArgs,2,6,canvas+"\n"+editor);
  await expect(requireCurrentEditorCutV1(root,ticket,parent)).rejects.toThrow();
 }finally{await rm(root,{recursive:true,force:true})}
});
