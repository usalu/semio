import {expect,test} from "bun:test";
import Ajv from "ajv";
import {writeAxeReportV1,type AxeReportV1} from "./wfc-axe-report.ts";
import cases from "./wfc-axe-report-cases.json" with {type:"json"};

test("atomic report checkpoints preserve route evidence and failures",async()=>{
 const valid=new Ajv({strict:true}).compile({type:"object",required:["status","reports","errors"],properties:{status:{enum:["running","complete","failed"]},reports:{type:"array"},errors:{type:"array",items:{type:"string"}}}});
 const files=new Map<string,string>(),calls:string[]=[];let fail=false;
 const ports={mkdir:async()=>{},writeFile:async(path:string,data:string)=>{calls.push("write");files.set(path,data);},rename:async(from:string,to:string)=>{calls.push("rename");if(fail)throw Error("rename failed");files.set(to,files.get(from)!);files.delete(from);}};
 for(const row of cases){expect(valid(row)).toBe(true);const report={browser:"webkit",publicationManifestSha256:"a".repeat(64),scope:"test",...row} as AxeReportV1;await writeAxeReportV1("/out/report.json",report,ports as never);expect(JSON.parse(files.get("/out/report.json")!)).toEqual(report);}
 expect(calls).toEqual(["write","rename","write","rename","write","rename"]);
 const before=files.get("/out/report.json");fail=true;
 await expect(writeAxeReportV1("/out/report.json",{browser:"webkit",publicationManifestSha256:"b",scope:"test",status:"running",reports:[],errors:[]},ports as never)).rejects.toThrow("rename failed");
 expect(files.get("/out/report.json")).toBe(before);
});
