import{fileURLToPath,pathToFileURL}from"node:url";
const root=process.cwd(),build=root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/",load=(path:string)=>import(build+path);
const{trampolineKernelEntriesV1}=await load("🏛️sealed/🚦️trampoline/🟦️.ts"),{promoteLiveTreeV1}=await load("🏛️sealed/🔁️promoter/🟦️.ts"),{withSealedPromotionCapacityV1}=await load("🏛️sealed/🔁️promoter/🎟️capacity/🟦️.ts"),{createNxAuthorizerReadSessionV1}=await load("../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🟦️.ts"),{repositoryCommandKernelKeyV1}=await load("⌨️command/🧭️selection/🟦️.ts");
const door=repositoryCommandKernelKeyV1(fileURLToPath(pathToFileURL(build+"🏛️sealed/🚪️entry/🟦️.ts"))),entries=[door,...trampolineKernelEntriesV1(["repo","run","repo-mcp:install"],process.env)];
const footprint=async()=>{const{systemDarwinFootprintPortV1}=await import(root+"/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🍏️native-footprint/🟦️.ts"),port=systemDarwinFootprintPortV1();return()=>Math.round((port?.footprint(process.pid)??0)/1048576);};
const held=await footprint();let peak=0;const timer=setInterval(()=>{peak=Math.max(peak,held());},100);
const write=(text:string)=>{if(!/Storing|Speichere/.test(text))process.stdout.write(text);};
await withSealedPromotionCapacityV1(process.env,write,undefined,async(admitted:Record<string,string>,signal:AbortSignal,due:{(): Promise<void>;signal?:()=>AbortSignal;mode?:()=>string})=>{
 const generation=createNxAuthorizerReadSessionV1();
 for(const entry of entries){const own=due.signal?.()??signal,name=entry.split("/").slice(-2).join("/"),began=Date.now();peak=held();
  try{const result=await promoteLiveTreeV1(root,entry,admitted,write,own,{generation,due,current:process.env.PROBE_CURRENT==="1",signal:own});console.log("ENTRY",name,result.status,"rows",result.rows.length,"seconds",(Date.now()-began)/1000,"peakMB",Math.max(peak,held()),"nowMB",held(),"mode",due.mode?.());}
  catch(error){console.log("ENTRY",name,"FAILED",String((error as Error).message).slice(0,300),"peakMB",Math.max(peak,held()));}
 }
},{phased:true});
clearInterval(timer);
