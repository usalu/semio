/** ⏱️ Times the proof of one moment over the closures of all entries, reading only.
 * Usage: cd /tmp && BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 ~/Library/Caches/semio/runtimes/bun/<hash>/bun "<T>/moment-time.ts" <overlay-with-the-stage> [tree-to-read] [cold|warm] [runs]
 * Writes nothing into the tree or a store: the only writes of the capture are its memo file and the site rows beside it (`🔏️authorizers/🧊️memo/🟦️.ts:213`, `🔏️authorizers/🟦️.ts:157`, its path set at `:347`), both below the folder of the memo file, which is a fresh temporary folder here; the proof itself only stats and reads (`🏛️sealed/🕰️moment/🟦️.ts`). No promotion, pointer, snapshot or refusal row is called. */
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join,resolve}from"node:path";

const[overlayArgument,treeArgument,mode="cold",runsArgument="1"]=process.argv.slice(2);
if(!overlayArgument||!["cold","warm"].includes(mode))throw Error("usage: moment-time.ts <overlay> [tree] [cold|warm] [runs]");
const overlay=resolve(overlayArgument),tree=resolve(treeArgument??overlay),library=join(overlay,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),sealed=join(library,"🏗️build/🏛️sealed"),authorizers=join(library,"⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers");
const{sealedMomentV1}=await import(join(sealed,"🕰️moment/🟦️.ts")),{sealedCaptureOptionsV1}=await import(join(sealed,"🔁️promoter/🟦️.ts")),{specifiersOfV1}=await import(join(sealed,"📤️promotion/🟦️.ts")),{sealedPolicyV1:policy}=await import(join(sealed,"🟦️.ts"));
const{captureNxAuthorizerSourcesV1}=await import(join(authorizers,"🟦️.ts")),{createNxAuthorizerReadSessionV1,withNxAuthorizerReadSessionV1,NX_AUTHORIZER_GENERATION_MAXIMUM_BYTES_V1}=await import(join(authorizers,"🔒️read-session/🟦️.ts")),{nxAuthorizerMemoFileV1}=await import(join(authorizers,"🧊️memo/🟦️.ts"));
const{repositoryCommandKernelKeyV1}=await import(join(library,"🏗️build/⌨️command/🧭️selection/🟦️.ts")),{default:schema}=await import(join(library,"🏗️build/⌨️command/🧭️selection/🧬️schema/🔣️.json"),{with:{type:"json"}});
const entries=[join(sealed,"🚪️entry/🟦️.ts"),...Object.values(schema.properties.kernels.const as Record<string,string>).map(path=>join(library,"🏗️build/⌨️command",path))].map(path=>repositoryCommandKernelKeyV1(path));

const run=async(memo:string)=>{
 const generation=createNxAuthorizerReadSessionV1(NX_AUTHORIZER_GENERATION_MAXIMUM_BYTES_V1),signal=new AbortController().signal,captures:number[]=[],starts:number[]=[],moved:Set<string>[]=[];
 let peak=0;const sample=()=>{peak=Math.max(peak,process.memoryUsage().rss);},timer=setInterval(sample,100),began=performance.now();
 const moment=await sealedMomentV1({root:tree,cache:generation.files,signal,rounds:policy.promotion.moment.rounds,milliseconds:policy.promotion.moment.milliseconds,
  specifiers:(path:string,text:string)=>{moved.at(-1)?.add(path);return specifiersOfV1(path,text,policy);},
  pause:()=>Bun.sleep(policy.settleMilliseconds),
  capture:async()=>{const from=performance.now();generation.listings.clear();generation.kinds.clear();for(const entry of entries){await withNxAuthorizerReadSessionV1(generation,()=>captureNxAuthorizerSourcesV1(tree,entry,signal,sealedCaptureOptionsV1(false,nxAuthorizerMemoFileV1(memo,tree,entry,true))));sample();}captures.push(Math.round(performance.now()-from));},
  step:()=>{starts.push(performance.now());moved.push(new Set());}});
 const ended=performance.now();clearInterval(timer);sample();
 return{mode,entries:entries.length,files:generation.files.size,proven:"since" in moment,moving:"moving" in moment?moment.moving:null,milliseconds:Math.round(ended-began),captureMilliseconds:captures,rounds:moment.rounds,roundMilliseconds:starts.map((start,at)=>Math.round((starts[at+1]??ended)-start)),movedPerRound:moved.map(set=>set.size),moved:[...new Set(moved.flatMap(set=>[...set]))].slice(0,20),peakMegabytes:Math.round(peak/1048576)};
};
for(let count=0;count<Number(runsArgument);count++){
 const memo=mkdtempSync(join(tmpdir(),"moment-memo-"));
 try{
  if(mode==="warm")await run(memo);
  console.log(JSON.stringify(await run(memo)));
 }finally{rmSync(memo,{recursive:true,force:true});}
}
process.exit(0);
