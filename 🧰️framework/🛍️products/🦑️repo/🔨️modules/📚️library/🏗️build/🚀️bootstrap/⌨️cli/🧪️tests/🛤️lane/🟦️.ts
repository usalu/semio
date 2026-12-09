/** 🛤️ Contract: a snapshot root run reads the owner manifest of a recovery plan from its own lane, so the lane image that admits only the lane's files never refuses the read of the live tree; a live run reads the live tree. */
import {afterAll,expect,test} from "bun:test";
import {copyFileSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {readNativeRepoRecoveryPlanV1} from "../../🟦️.ts";
import protocolSchema from "../../🧬️schema/🔣️.json";
import snapshotPolicy from "../../../../📸️snapshot/🔣️.json";

const protocol=protocolSchema.$defs.Protocol.const,scratches:string[]=[];
afterAll(()=>{for(const path of scratches)rmSync(path,{recursive:true,force:true});});
const scratch=()=>{const path=realpathSync(mkdtempSync(join(tmpdir(),"recovery-lane-")));scratches.push(path);return path;};
const manifest=join(protocol.owner,"📋️project.json");
const args=["run",protocol.project+":"+protocol.targets[0]!];
const withEnvironment=<T>(values:Record<string,string>,body:()=>T):T=>{
 const names=snapshotPolicy.environment,keys=[names.receipt,names.marker,"SEMIO_WORKSPACE_ROOT"],saved=keys.map(key=>process.env[key]);
 Object.assign(process.env,values);
 try{return body();}finally{keys.forEach((key,index)=>{if(saved[index]===undefined)delete process.env[key];else process.env[key]=saved[index];});}
};

test("a snapshot run reads the owner manifest of the recovery plan from its lane, not from the live tree",()=>{
 const base=scratch(),live=join(base,"live"),lane=join(base,"lane");
 mkdirSync(live);mkdirSync(join(lane,dirname(manifest)),{recursive:true});copyFileSync(join(process.cwd(),manifest),join(lane,manifest));
 const receipt=join(base,"lane.receipt.json");writeFileSync(receipt,JSON.stringify({mode:"root",liveRoot:live,snapshotRoot:lane}));
 const plan=withEnvironment({[snapshotPolicy.environment.receipt]:receipt,[snapshotPolicy.environment.marker]:"1",SEMIO_WORKSPACE_ROOT:lane},()=>readNativeRepoRecoveryPlanV1(live,args));
 expect(plan?.kind).toBe("frontend");
 expect(plan?.owner).toBe(join(live,protocol.owner));
});

test("a live run still reads the owner manifest of the tree it names",()=>{
 const live=scratch();
 expect(()=>readNativeRepoRecoveryPlanV1(live,args)).toThrow();
 mkdirSync(join(live,dirname(manifest)),{recursive:true});copyFileSync(join(process.cwd(),manifest),join(live,manifest));
 expect(readNativeRepoRecoveryPlanV1(live,args)?.kind).toBe("frontend");
});
