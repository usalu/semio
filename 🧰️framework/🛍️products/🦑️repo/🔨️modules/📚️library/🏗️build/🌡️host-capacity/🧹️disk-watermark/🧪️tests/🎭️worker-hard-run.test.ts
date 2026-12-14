import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {DISK_WATERMARK_POLICY_V1,diskWatermarkReclaimV1,resolveDiskWatermarksV1} from "../🟦️.ts";
import {diskWatermarkRoleV1} from "../🔌️real/🟦️.ts";

const marks=resolveDiskWatermarksV1({platform:"darwin",totalBytes:2e12,policy:DISK_WATERMARK_POLICY_V1} as never);
const build=["unit-cache","cargo-store","compile-cache-rust","compile-cache-products","remote-cache"];
const registration=(root:string,keys:Record<string,string>|undefined)=>{const directory=join(root,".cache","f","identity");mkdirSync(directory,{recursive:true});if(keys!==undefined)writeFileSync(join(directory,"registration.json"),JSON.stringify({keys}));};

test("the role comes from the origin record: only the admin key makes a coordinator, anything unknown is a worker",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"role-")));
 expect(diskWatermarkRoleV1(root)).toBe("worker");
 registration(root,{worker:"a",submit:"b"});expect(diskWatermarkRoleV1(root)).toBe("worker");
 registration(root,{worker:"a",admin:""});expect(diskWatermarkRoleV1(root)).toBe("worker");
 registration(root,{worker:"a",admin:"k"});expect(diskWatermarkRoleV1(root)).toBe("coordinator");
 writeFileSync(join(root,".cache","f","identity","registration.json"),"{broken");expect(diskWatermarkRoleV1(root)).toBe("worker");
});

test("a worker's hard run clears temporary areas only, never a build cache, until workerBuildCaches says otherwise",()=>{
 const worker=diskWatermarkReclaimV1("hard",1e9,marks,DISK_WATERMARK_POLICY_V1,"bytes",undefined,"worker").arguments,unknown=diskWatermarkReclaimV1("hard",1e9,marks).arguments;
 expect(DISK_WATERMARK_POLICY_V1.workerBuildCaches).toBe(false);
 expect(unknown).toEqual(worker);
 expect(worker.some(argument=>argument.startsWith("--except")||argument.startsWith("--within"))).toBe(false);
 const areas=worker.find(argument=>argument.startsWith("--area="))!.slice(7).split(",");
 expect(areas).toEqual([...DISK_WATERMARK_POLICY_V1.workerAreas]);
 for(const id of build)expect(areas).not.toContain(id);
 const open=diskWatermarkReclaimV1("hard",1e9,marks,{...DISK_WATERMARK_POLICY_V1,workerBuildCaches:true},"bytes",undefined,"worker").arguments;
 expect(open.some(argument=>argument.startsWith("--except="))).toBe(true);
});

test("the coordinator keeps the whole-machine hard run and the soft level is the same for both roles",()=>{
 const coordinator=diskWatermarkReclaimV1("hard",1e9,marks,DISK_WATERMARK_POLICY_V1,"bytes",undefined,"coordinator").arguments;
 expect(coordinator.some(argument=>argument.startsWith("--except="))&&coordinator.includes("--within=180")&&!coordinator.some(argument=>argument.startsWith("--area"))).toBe(true);
 const soft=(role:"worker"|"coordinator")=>diskWatermarkReclaimV1("soft",1e9,marks,DISK_WATERMARK_POLICY_V1,"bytes",undefined,role).arguments;
 expect(soft("worker")).toEqual(soft("coordinator"));
 expect(soft("worker").join(" ")).toContain("--area=unit-cache,cargo-store,source-snapshots");
});
