/** 🌱️ A full graph image on a host with about 24 GiB free must grow: the growth floor of the graph partition may not exceed what a worker host keeps free.
 * @see ../../📐️elastic/🚦️headroom/🟦️.ts */
import{expect,test}from"bun:test";
import fixture from"../../📐️elastic/🚦️headroom/🧪️tests/🧫️fixtures/🔣️.json"with{type:"json"};
import{elasticGrowthCeilingV1}from"../../📐️elastic/🟦️.ts";
import{elasticHeadroomPlanV1}from"../../📐️elastic/🚦️headroom/🟦️.ts";
const GiB=1073741824,graph={...fixture.rule,growHostFreeFloorBytes:8*GiB},facts={availableBytes:859272*1024,requiredBytes:GiB,imageBytes:4*GiB,hostFreeBytes:25477640*1024,allocatedBytes:3317708*1024};
test("graph growth floor leaves room to grow on a host with 24 GiB free",()=>{
 expect(graph.growHostFreeFloorBytes).toBeLessThan(facts.hostFreeBytes);
 const plan=elasticHeadroomPlanV1(graph,facts);
 expect(plan.kind).toBe("grow");
 if(plan.kind==="grow"){expect(plan.targetBytes).toBeGreaterThan(facts.imageBytes);expect(facts.hostFreeBytes+facts.allocatedBytes-plan.targetBytes).toBeGreaterThanOrEqual(graph.growHostFreeFloorBytes);}
});
test("growth ceiling equals an independent computation and still keeps the host floor",()=>{
 const run=Bun.spawnSync(["python3","-I","-c","import sys,json;r=json.loads(sys.argv[1]);f,a=int(sys.argv[2]),int(sys.argv[3]);t=f+a;print(min(r['maximumBytes'],max(0,t-max(r['growHostFreeFloorBytes'],t*r['growHostFreeFloorPercent']//100))))",JSON.stringify(graph),String(facts.hostFreeBytes),String(facts.allocatedBytes)]);
 expect(run.exitCode,run.stderr.toString()).toBe(0);
 const ceiling=elasticGrowthCeilingV1(graph,facts.hostFreeBytes,facts.allocatedBytes);
 expect(ceiling).toBe(Math.min(Number(run.stdout.toString().trim()),ceiling));
 expect(ceiling).toBeGreaterThan(facts.imageBytes);
 expect(elasticGrowthCeilingV1(graph,2*GiB,0)).toBe(0);
});
