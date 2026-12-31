import {mkdirSync,mkdtempSync,rmSync,writeFileSync,copyFileSync,existsSync,readFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createHash} from "node:crypto";

const root=process.argv[2]!,land=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land");
const {runLandCliV1}=await import(join(land,"⌨️command/🟦️.ts")),{typecheckCacheDirectoryV1}=await import(join(land,"../🔬️typecheck/🟦️.ts"));
const folder=mkdtempSync(join(tmpdir(),"land-blockers-"));
try{
 if(process.argv[3]==="graph"){
  const {affectedGraphStepsV1}=await import(join(land,"../🔬️test-file/🎯️affected/🟦️.ts")),{readTestFilePolicyV1}=await import(join(land,"../🔬️test-file/🟦️.ts")),{landLiveTextV1}=await import(join(land,"📖️live-read/🟦️.ts"));
  const testing=readTestFilePolicyV1(),held=join(typecheckCacheDirectoryV1(root),testing.affected.indexFile),cache=join(folder,"index");mkdirSync(cache);if(existsSync(held))copyFileSync(held,join(cache,testing.affected.indexFile));
  const steps=affectedGraphStepsV1(root,testing.affected,[...testing.extensions],cache,landLiveTextV1),begin=performance.now();let taken=0,said=begin,result;
  for(;;){const step=steps.next();if(step.done){result=step.value;break;}taken++;const now=performance.now();if(now-said>5000){said=now;console.log("graph steps",taken,"after",((now-begin)/1000).toFixed(1),"s");}if(now-begin>45000)break;}
  console.log(JSON.stringify({indexCopied:existsSync(held),finished:result!==undefined,steps:taken,seconds:(performance.now()-begin)/1000,files:result?.files.size,imports:result?.importers.size}));
 }else{
 const tree=join(folder,"root"),stage=join(folder,"stage"),hash=(text:string)=>createHash("sha256").update(text).digest("hex"),patch="diff --git a/✏️s/a.ts b/✏️s/a.ts\n--- a/✏️s/a.ts\n+++ b/✏️s/a.ts\n@@ -1 +1 @@\n-export const a=1;\n+export const a=2;\n";
 mkdirSync(join(tree,"✏️s"),{recursive:true});mkdirSync(stage);writeFileSync(join(tree,"✏️s/a.ts"),"export const a=1;\n");writeFileSync(join(stage,"input.patch"),patch);
 writeFileSync(join(stage,"patch-stage.json"),JSON.stringify({version:1,lane:"x",patch:"input.patch",patchSha256:hash(patch),files:[{path:"✏️s/a.ts",pre:hash("export const a=1;\n"),post:hash("export const a=2;\n")}]}));
 const lines:string[]=[],code=await runLandCliV1(tree,["--language=en","check",stage],{},(line:string)=>lines.push(line),{directory:tree,notice:(line:string)=>lines.push(line)});
 console.log(code,lines.join("\n").replaceAll(folder,"<scratch>"));
 }
}finally{rmSync(folder,{recursive:true,force:true});}
