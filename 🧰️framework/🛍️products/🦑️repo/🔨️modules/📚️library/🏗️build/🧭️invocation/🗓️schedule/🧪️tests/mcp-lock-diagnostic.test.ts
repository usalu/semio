import{expect,test}from"bun:test";
import{mkdtempSync,readFileSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{appendTaskLogV1}from"../📜️task-log/🟦️.ts";
import{CargoLockRefusedV1}from"../../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts";
import corpus from"../../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧪️tests/🧫️fixtures/🧾️diagnostic.json";
import{scheduledTaskFailureLinesV1}from"../🟦️.ts";

test("MCP native preparation task logs the bounded Cargo resolver stderr",()=>{
 const row=corpus.cases.find(row=>row.name==="nested-manifest-cause")!,error=new CargoLockRefusedV1("en",null,{en:"Short resolver refusal",de:"Kurze Resolver-Ablehnung"},{version:1,status:row.status,signal:null,stderr:row.stderr,stdout:row.stdout,truncated:false});
 const lines=scheduledTaskFailureLinesV1(["mcp-native-preparation"],error);
 const directory=mkdtempSync(join(tmpdir(),"mcp-diagnostic-"));try{const file=join(directory,"task.log");for(const line of lines)appendTaskLogV1(file,line);expect(readFileSync(file,"utf8")).toContain(row.stderr.trimEnd());}finally{rmSync(directory,{recursive:true,force:true});}
 expect(lines).toHaveLength(2);expect(lines[0]).toContain("Short resolver refusal");expect(lines[1]).toBe(row.stderr.trimEnd());expect(lines[1]).toContain("package workspace root is missing");expect(lines[1]).not.toContain(row.stdout);
 expect(scheduledTaskFailureLinesV1(["other"],error)).toHaveLength(1);
 expect(scheduledTaskFailureLinesV1(["mcp-native-preparation"],new Error("unrelated",{cause:error}))).toHaveLength(1);
 const empty=new CargoLockRefusedV1("en",null,{en:"Short",de:"Kurz"},{version:1,status:1,signal:null,stderr:"",stdout:"private",truncated:false});
 expect(scheduledTaskFailureLinesV1(["mcp-native-preparation"],empty)).toHaveLength(1);
});
