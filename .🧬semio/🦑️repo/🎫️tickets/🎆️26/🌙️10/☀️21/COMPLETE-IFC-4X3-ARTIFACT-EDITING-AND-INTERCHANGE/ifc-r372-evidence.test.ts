/** 🧪 Exercises receipt accounting without starting a browser or writing a release. */
import {expect,test} from "bun:test";
import {basename,relative} from "node:path";
import {parseR372SweepEvidence} from "./ifc-r372-evidence.ts";
import {r372BrowserFiles,r372BrowserSlices,r372Normal,r372Auth,r372Pin} from "./ifc-r372-browser-sweep.ts";
const registry="a".repeat(64),record={command:"repo tools exec bun -- ifc-r372-browser-sweep.ts --run",state:"finished",exitCode:0};
function fixture(){
 const parts=r372BrowserSlices.map((files,i)=>{
  const site=i===15||i===16||i===18||i===21?r372Auth:r372Normal;
  const results=files.map((file,j)=>relative(process.cwd(),file)+":\n(pass) case "+j+" [1ms]").join("\n");
  const marker={slice:i+"/24",candidate:site,manifestSha256:r372Pin,caseManifest:registry,cases:files.map(file=>basename(file)),exit:0};
  return "bun test v1.4.2\n"+results+"\n "+files.length+" pass\n 0 fail\n "+files.length+" expect() calls\nRan "+files.length+" tests across "+files.length+" files. [1ms]\n"+JSON.stringify(marker)+"\n";
 });
 return parts.join("")+JSON.stringify({candidate:r372Normal,manifestSha256:r372Pin,caseManifest:registry,outcomes:Array(24).fill(0)})+"\n";
}
test("a complete exact receipt accounts every required file",()=>{
 expect(parseR372SweepEvidence(record,fixture(),registry)).toEqual({files:r372BrowserFiles.length,cases:r372BrowserFiles.length,assertions:r372BrowserFiles.length});
});
test("missing, skipped, altered or non-top-level evidence refuses",()=>{
 const text=fixture();
 for(const bad of [
  text.replace('"slice":"1/24"','"slice":"7/24"'),
  text.replace("(pass) case 0","(skip) case 0"),
  text.replace(r372Pin,"f".repeat(64)),
  text.replace("bun test v1.4.2",""),
  text.replace('"outcomes":[0,0','"outcomes":[1,0'),
 ])expect(()=>parseR372SweepEvidence(record,bad,registry)).toThrow();
 expect(()=>parseR372SweepEvidence({...record,state:"running"},text,registry)).toThrow();
 expect(()=>parseR372SweepEvidence({...record,command:"unrelated"},text,registry)).toThrow();
});
