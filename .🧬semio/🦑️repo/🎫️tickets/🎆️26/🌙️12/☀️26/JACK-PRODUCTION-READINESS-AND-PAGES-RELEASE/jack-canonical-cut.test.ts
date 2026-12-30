import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {requireJackCanonicalTranscriptV1} from "./jack-canonical-cut";
import fixture from "./jack-canonical-cut.json" with {type:"json"};
const jack="✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack";
for(const [name,workspaces,indexes,staged,passed,accepted] of fixture as [string,string[],number[],boolean,boolean,boolean][]){
 test(name,()=>{
  const db=new Database(":memory:");
  try{
   const oracle=db.query("select count(*)>0 and count(*)=count(distinct value) and min((select value from json_each(?2) where key=w.key)=w.key+1)=1 and sum(value=?3)=1 and ?4=1 and ?5=1 as accepted from json_each(?1) w").get(JSON.stringify(workspaces),JSON.stringify(indexes),jack,+staged,+passed) as {accepted:number};
   expect(Boolean(oracle.accepted)).toBe(accepted);
   const log=[
    ...workspaces.map((workspace,i)=>`[stage] (${indexes[i]}/${workspaces.length}) locking ${workspace}`),
    ...workspaces.map(workspace=>workspace+"/Cargo.lock: "+(workspace===jack&&staged?"regenerated and staged":"already current")),
    `stage lock ${passed?"passed":"failed"} in 1.2 s`
   ].join("\n");
   const verify=()=>requireJackCanonicalTranscriptV1(log);
   if(accepted){
    expect(verify()).toEqual({writes:[jack+"/Cargo.lock"],deletes:[]});
    const withDeletion=log.replace("stage lock passed","retired/Cargo.lock: deletion staged (its workspace is gone)\nstage lock passed");
    expect(requireJackCanonicalTranscriptV1(withDeletion)).toEqual({writes:[jack+"/Cargo.lock"],deletes:["retired/Cargo.lock"]});
    expect(()=>requireJackCanonicalTranscriptV1(withDeletion.replace("retired/Cargo.lock","../Cargo.lock"))).toThrow();
   }else expect(verify).toThrow();
  }finally{db.close()}
 });
}
