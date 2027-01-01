/** 🧪 Checks complete, interrupted, and altered R373 release receipts. */
import {expect,test} from "bun:test";
import {basename,relative,resolve} from "node:path";
import {r372BrowserSlices} from "./ifc-r372-browser-sweep.ts";
import {parseR373PassingSlices,parseR373ReleaseEvidence,r373Auth,r373Normal,r373Pin,r373Registry} from "./ifc-r373-release-evidence.ts";
const root=import.meta.dirname;
const units=["ifc-cpu-face-pass.test.ts","ifc-cpu-texture-oracle.test.ts","ifc-mixed-gpu-face-plan.test.ts","ifc-r373-portable.test.ts"].map(f=>resolve(root,f));
const browser=resolve(root,"ifc-mixed-editor-browser.test.ts");
const files=[...r372BrowserSlices,units,[browser],[browser],[browser]];
const command="repo capacity run --memory=768 -- repo tools exec --light bun -- ifc-r373-browser";
const normal={command,state:"finished",exitCode:0};
function receipt(){
 const outcomes=Array(files.length).fill(0);
 const parts=files.map((slice,i)=>{
  const marker={slice:i+"/28",candidate:[15,16,18,21,25,26,27].includes(i)?r373Auth:r373Normal,manifestSha256:r373Pin,registry:r373Registry,cases:slice.map(f=>basename(f)),engine:["chromium","webkit","webkit-software"][i-25],exit:0};
  const tests=slice.map(file=>relative(process.cwd(),file)+":\n(pass) case [1ms]\n").join("\n");
  const count=slice.length;
  return "bun test v1\n"+tests+"\n "+count+" pass\n 0 fail\n "+count+" expect() calls\nRan "+count+" test"+(count===1?"":"s")+" across "+count+" file"+(count===1?"":"s")+".\n"+JSON.stringify(marker)+"\n";
 });
 const result=JSON.stringify({mode:"--run",candidate:r373Normal,manifestSha256:r373Pin,registry:r373Registry,indices:files.map((_,i)=>i),outcomes});
 return {parts,result};
}
test("every retained regression and each engine must bind to the exact release",()=>{
 const {parts,result}=receipt(),whole=parts.join("")+result;
 expect(parseR373ReleaseEvidence(normal,whole)).toEqual({uniqueFiles:419,files:421,cases:421,assertions:421});
 expect(parseR373PassingSlices(parts.slice(0,4).join("")).map(row=>row.index)).toEqual([0,1,2,3]);
 expect(()=>parseR373ReleaseEvidence({...normal,state:"running"},whole)).toThrow();
 expect(()=>parseR373ReleaseEvidence(normal,whole.replace("(pass) case","(skip) case"))).toThrow();
 expect(()=>parseR373ReleaseEvidence(normal,whole.replace(r373Pin,"0".repeat(64)))).toThrow();
 expect(()=>parseR373ReleaseEvidence(normal,parts.slice(1).join("")+result)).toThrow();
});

test("only both explicitly bound pixel replacements can close the known failed slices",()=>{
 const {parts,result}=receipt();
 const corrections=[
  {i:16,file:"ifc-r373-signed-browser.test.ts",label:"signed texture coordinates repeat on both sides of zero in type and placed IFC previews"},
  {i:21,file:"ifc-r373-quarter-turn-browser.test.ts",label:"explicit authored quarter turns map pixels and preserve native IFC in both preview paths"},
 ];
 const revised=JSON.parse(result);
 const copied=[...parts];
 const logs=[];
 for(const {i,file,label} of corrections){
  revised.outcomes[i]=1;
  copied[i]=copied[i]!.replace("(pass) case","error: expect(received).toEqual(expected)\n(fail) "+label)
   .replace(" 1 pass\n 0 fail"," 0 pass\n 1 fail").replace('"exit":0','"exit":1');
  const heading=relative(process.cwd(),resolve(root,file))+":";
  logs.push("bun test v1\n"+heading+"\n(pass) "+label+" [1ms]\n 1 pass\n 0 fail\n 1 expect() calls\nRan 1 test across 1 file.\n"+
   JSON.stringify({correction:file,slice:i,pin:r373Pin,registry:r373Registry})+"\n");
 }
 const run={...normal,state:"failed",exitCode:1},whole=copied.join("")+JSON.stringify(revised);
 const fixed={record:{...normal,command:"ifc-r373-receipt-correction"},output:logs.join("")};
 expect(parseR373ReleaseEvidence(run,whole,fixed)).toEqual({uniqueFiles:419,files:421,cases:421,assertions:421});
 expect(()=>parseR373ReleaseEvidence(run,whole)).toThrow("Pixel correction evidence");
 expect(()=>parseR373ReleaseEvidence(run,whole,{...fixed,output:logs[0]!})).toThrow();
 expect(()=>parseR373ReleaseEvidence(run,whole.replace("error: expect(received).toEqual(expected)","error: timeout"),fixed)).toThrow();
});
