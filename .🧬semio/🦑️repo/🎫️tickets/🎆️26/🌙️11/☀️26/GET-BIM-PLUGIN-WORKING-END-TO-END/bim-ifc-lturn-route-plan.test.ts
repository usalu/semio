import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {join,basename} from "node:path";
import {inspectLturnRoutePlanV1,lturnRoutePlanV1 as plan,schedulePlanV1} from "./bim-ifc-lturn-route-plan.ts";
import {selectBimFinalSourceV1} from "./bim-final-source.ts";
const folder=import.meta.dirname,root=join(folder,"🗑️generated"),signal=()=>new AbortController().signal;
const absent=new Set(["bim-candidate-source-1739.json","bim-candidate-source-mounted-dxf.json","bim-candidate-source-dxf-inflate.json","bim-candidate-source-ifc-preview.json",plan.outline,plan.final]);
const read=async(path:string)=>absent.has(basename(path))?undefined:readFile(path).catch(e=>{if(e.code==="ENOENT")return undefined;throw e});
test("no-write plan retains exact selected evidence and waits for missing ancestor",async()=>{
 const result=await inspectLturnRoutePlanV1(folder,process.cwd(),read,signal());
 expect(result.status).toBe("waiting-ancestry");expect(result.canRunRelease).toBe(false);
 if(result.status==="waiting-ancestry")expect(basename(result.pending)).toBe("bim-candidate-source-1739.json");
});
test("changed review, missing object and cancelled signal all refuse",async()=>{
 const changed=async(p:string)=>basename(p)===plan.reviewName?Buffer.from("{}"):read(p);
 await expect(inspectLturnRoutePlanV1(folder,process.cwd(),changed,signal())).rejects.toThrow("Unexpected plan input");
 const missing=async(p:string)=>p.includes("/sheet-objects/")?undefined:read(p);
 await expect(inspectLturnRoutePlanV1(folder,process.cwd(),missing,signal())).rejects.toThrow("Unexpected plan input");
 const c=new AbortController();c.abort();
 await expect(inspectLturnRoutePlanV1(folder,process.cwd(),read,c.signal)).rejects.toThrow();
});
test("distinct final name is not accepted by current release selector",async()=>{
 const bytes=Buffer.from("isolated candidate"),pin=Bun.SHA256.hash(bytes,"hex");
 await expect(selectBimFinalSourceV1(root,pin,signal(),async p=>basename(p)===plan.final?bytes:undefined)).rejects.toThrow("No final BIM source");
});

test("combined Schedule option stays isolated and requires its exact review",async()=>{
 const result=await inspectLturnRoutePlanV1(folder,process.cwd(),read,signal(),"schedule");
 expect(result.status).toBe("waiting-ancestry");expect(result.canRunRelease).toBe(false);
 expect(result.profile).toBe("schedule-outline");
 expect(basename(result.final)).toBe("bim-candidate-source-lturn-route-schedule-release.json");
 const bad=async(p:string)=>basename(p)===schedulePlanV1.reviewName?Buffer.from("{}"):read(p);
 await expect(inspectLturnRoutePlanV1(folder,process.cwd(),bad,signal(),"schedule")).rejects.toThrow("Unexpected plan input");
 const bytes=Buffer.from("isolated candidate"),pin=Bun.SHA256.hash(bytes,"hex");
 await expect(selectBimFinalSourceV1(root,pin,signal(),async p=>basename(p)===basename(result.final)?bytes:undefined)).rejects.toThrow("No final BIM source");
});
