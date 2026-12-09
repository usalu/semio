/** ⏱️ Measures what one lease turn (publish plus yield) costs the installed-paths scan and pins the contract of progress by time: turns are bounded by wall time, never by tree size, and the share of wall time spent in turns stays bounded however slow one turn is. The benchmark prints one `[BENCH]` JSON line per latency so before and after runs compare.
 * @see ../../🧬️schema/📥️install.json InstalledPathProtocol.progressIntervalMilliseconds */
import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {join} from "node:path";
import {lstatSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {javascriptInstallSchemaV1 as installSchema} from "../../🧱️schemas/🟦️.ts";

type Scan=(root:string,control:unknown,check:()=>void)=>Promise<{entries:number;sha256:string}>;
const policy=installSchema.$defs.InstalledPathProtocol.const as Record<string,number>;
const sleep=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));

const load=async():Promise<Scan>=>{
 const ts=await import("typescript"),source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("dependency-path.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="scanJavascriptDependencyInstalledPathsV1")!,code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,descriptors=await import("@semio-tech/framework-filesystem/observation/descriptor");
 const slow=(path:string,options:unknown)=>{for(const until=performance.now()+0.04;performance.now()<until;);return(lstatSync as any)(path,options);};
 return new Function("installSchema","createHash","lstatSync","withArtifactReadDirectoryV1","join","requireIssuedResourceControlV1","checkResourceLeaseControl",code+";return scanJavascriptDependencyInstalledPathsV1;")(installSchema,createHash,slow,descriptors.withArtifactReadDirectoryV1,join,()=>{},()=>{})as Scan;
};

const build=(root:string,directories:number,files:number)=>{for(let directory=0;directory<directories;directory++){mkdirSync(join(root,"d"+directory));for(let file=0;file<files;file++)writeFileSync(join(root,"d"+directory,"file-"+file+".js"),"x");}};

const measure=async(scan:Scan,root:string,turnMilliseconds:number)=>{
 let turns=0,turnWall=0;
 const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{const at=performance.now();turns++;await sleep(turnMilliseconds);turnWall+=performance.now()-at;},yieldContinuation:async()=>{const at=performance.now();await sleep(0);turnWall+=performance.now()-at;}};
 const started=performance.now(),result=await scan(root,control,()=>{}),wall=performance.now()-started;
 return{turns,turnWall,wall,entries:result.entries,sha256:result.sha256,share:turnWall/wall};
};

test("installed path scan turns are bounded by wall time and by a share of it, however slow one turn is",async()=>{
 const scan=await load(),root=mkdtempSync(join(tmpdir(),"turn-latency-"));
 try{
  build(root,40,300);
  const rows:Awaited<ReturnType<typeof measure>>[]=[];
  for(const turnMilliseconds of[0,5,50])rows.push({...await measure(scan,root,turnMilliseconds),turnMilliseconds}as never);
  console.log("[BENCH] "+JSON.stringify({purpose:"installed-paths-scan-turn-latency",files:40*300,progressIntervalMilliseconds:policy.progressIntervalMilliseconds??null,scanProgressWorkUnits:policy.scanProgressWorkUnits??null,turnOverheadRatio:policy.turnOverheadRatio??null,rows:rows.map(row=>({turnMilliseconds:(row as never as {turnMilliseconds:number}).turnMilliseconds,turns:row.turns,wallMilliseconds:Math.round(row.wall),turnTotalMilliseconds:Math.round(row.turnWall),share:Math.round(row.share*1000)/1000,entries:row.entries}))}));
  expect(policy.progressIntervalMilliseconds).toBeGreaterThanOrEqual(50);expect(policy.progressIntervalMilliseconds).toBeLessThanOrEqual(1000);
  expect(policy.scanProgressWorkUnits).toBeUndefined();expect(policy.turnOverheadRatio).toBeGreaterThanOrEqual(4);
  for(const row of rows){
   expect(row.sha256).toBe(rows[0]!.sha256);
   expect(row.turns).toBeLessThanOrEqual(Math.ceil(row.wall/policy.progressIntervalMilliseconds!)+1);
   if(row.turnWall>0)expect(row.share).toBeLessThanOrEqual(1/policy.turnOverheadRatio!+0.05);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
},180000);
