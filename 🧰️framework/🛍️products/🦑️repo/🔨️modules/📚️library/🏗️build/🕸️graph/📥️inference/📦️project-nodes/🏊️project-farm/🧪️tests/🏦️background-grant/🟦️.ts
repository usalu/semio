import{afterAll,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{holderStartV1}from"../../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import{tmpdir,uptime}from"node:os";
import{join}from"node:path";
import{GRAPH_FARM_POLICY_V1,planGraphFarmV1}from"../../🏊️pool/🟨️.mjs";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

const grant=(reservedMegabytes:number,extra:Record<string,string>={})=>{
 const root=mkdtempSync(join(realpathSync(tmpdir()),"farm-background-"));roots.push(root);
 const capacity=join(root,"capacity"),id="farm_background_0001",plan=JSON.stringify({version:1,id,jobs:8,cpu:8,memoryMegabytes:16384,fixedMegabytes:461,floorMegabytes:1981});
 mkdirSync(join(capacity,"grants"),{recursive:true});
 writeFileSync(join(capacity,"grants",id+".json"),JSON.stringify({id,operation:"run",jobs:8,cpu:8,reservedMegabytes,admittedAtMs:Date.now(),observedMegabytes:null,pid:process.pid,startMs:holderStartV1(process.pid).startMs,bootAtMs:Math.round((Date.now()-uptime()*1000)/1000)*1000}));
 return{LANG:"en_US.UTF-8",SEMIO_SLICE_LEAN:"off",SEMIO_HOST_CAPACITY_DIRECTORY:capacity,SEMIO_HOST_CAPACITY_PLAN:plan,...extra};
};

/** 🏦️ A background (batch) process plans its farm from the grant the gate gave it, never from the work or the cores of the host: its tree is judged against that grant, so a width the grant cannot pay for is killed whole. A foreground process keeps its width. */
test("a batch process holding a 7168 MB grant plans no more workers than the grant pays for, a foreground process plans its width",()=>{
 const input={projects:5577,cores:10},perWorker=GRAPH_FARM_POLICY_V1.workerMegabytes;
 const foreground=planGraphFarmV1({...input,environment:grant(7168,{SEMIO_HOST_CAPACITY_PRIORITY:"interactive"})}),background=planGraphFarmV1({...input,environment:grant(7168,{SEMIO_HOST_CAPACITY_PRIORITY:"batch"})});
 expect(foreground.workers).toBeGreaterThan(4);
 expect(background.workers).toBeGreaterThanOrEqual(1);expect(background.workers).toBeLessThanOrEqual(Math.floor(7168/perWorker)-1);
 expect(background.reason).toBe("grant");
});

test("a batch process whose grant cannot pay for one worker beside its parent plans its own pool only",()=>{
 const background=planGraphFarmV1({projects:5577,cores:10,environment:grant(1024,{SEMIO_HOST_CAPACITY_PRIORITY:"batch"}),minimumWorkers:1});
 expect(background.workers).toBe(1);
});

test("a batch process without any grant is not bounded by a grant it does not have",()=>{
 const background=planGraphFarmV1({projects:5577,cores:10,environment:{SEMIO_HOST_CAPACITY_PRIORITY:"batch",SEMIO_SLICE_LEAN:"off"}});
 expect(background.reason).not.toBe("grant");
});
