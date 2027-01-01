import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {link,mkdir,readFile,rm,writeFile} from 'node:fs/promises';
import {randomUUID} from 'node:crypto';
import {join} from 'node:path';
import {setTimeout as delay} from 'node:timers/promises';
import {assertApprovedBimLockReviewV1} from './bim-lock-review.ts';

const digest=/^[a-f0-9]{64}$/u;
const sha=(value:Uint8Array)=>Bun.SHA256.hash(value,'hex');
type Watch={state:string;exitCode?:number};
type Anchor={pin:string;sourceCut:string;planPin:string;closure:string};
type Report={pin:string;reviewPin:string;accepted:boolean};
type Selection={pin:string;runnerPin:string};
type Ports={state():Promise<Watch>;anchor():Promise<Anchor>;selection():Promise<Selection|undefined>;runnerPin():Promise<string>;report(anchor:Anchor):Promise<Report|undefined>;wait():Promise<void>;source(anchorPin:string,reportPin:string,reviewPin:string):Promise<string>;artifacts(sourcePin:string):Promise<void>};

/** 🔒 Advances only after the linked lock verifier and append-once reviewed selection agree. */
export async function runBimLockContinuationV1(input:{watcher:string;anchorPin:string;signal:AbortSignal},ports:Ports){
 assert.ok(/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(input.watcher)&&digest.test(input.anchorPin),'Invalid continuation identity');
 input.signal.throwIfAborted();
 const anchor=await ports.anchor();assert.equal(anchor.pin,input.anchorPin,'Frozen anchor changed');
 let selection:Selection|undefined;
 for(;;){
  input.signal.throwIfAborted();
  const state=await ports.state();assert.ok(state.state==='running'||state.state==='finished'&&state.exitCode===0,'Native lock watcher did not succeed');
  const next=await ports.selection();
  if(next){assert.ok(digest.test(next.pin)&&digest.test(next.runnerPin),'Malformed source selection');if(selection)assert.deepEqual(next,selection,'Source selection changed');else selection=next;}
  else assert.ok(!selection,'Source selection disappeared');
  if(state.state==='finished'&&selection)break;
  await ports.wait();
 }
 const selected=selection!;
 const checkSelection=async()=>{assert.deepEqual(await ports.selection(),selected,'Source selection changed');assert.equal(await ports.runnerPin(),selected.runnerPin,'Source selection changed')};
 await checkSelection();
 const report=await ports.report(anchor);assert.ok(report?.accepted&&digest.test(report.pin)&&digest.test(report.reviewPin),'Accepted native lock report unavailable');
 const sourcePin=await ports.source(input.anchorPin,report.pin,report.reviewPin);assert.ok(digest.test(sourcePin),'Invalid candidate source receipt');
 input.signal.throwIfAborted();await checkSelection();
 await ports.artifacts(sourcePin);
 return {sourcePin,reportPin:report.pin,reviewPin:report.reviewPin,selectionPin:selected.pin};
}

/** 🚪 Serializes this continuation identity; an abandoned lease is refused for explicit recovery. */
export async function withBimContinuationLeaseV1<T>(path:string,body:()=>Promise<T>):Promise<T>{
 await mkdir(path);
 try{await writeFile(join(path,'owner.json'),JSON.stringify({pid:process.pid,startedAt:Date.now()})+'\n',{flag:'wx'});return await body()}finally{await rm(path,{recursive:true,force:true})}
}
/** 🧷 Publishes one complete coordinator selection without replacing an earlier selection. */
export async function publishBimContinuationSelectionV1(path:string,runner:string,runnerPin:string){
 assert.ok(digest.test(runnerPin)&&sha(await readFile(runner))===runnerPin,'Source selection changed');
 const bytes=Buffer.from(JSON.stringify({schema:'semio.bim.continuation-selection/v1',runnerPin})+'\n');
 const temporary=path+'.'+randomUUID()+'.tmp';
 try{await writeFile(temporary,bytes,{flag:'wx'});await link(temporary,path);return sha(bytes)}finally{await rm(temporary,{force:true})}
}

async function main(args:string[]){
 const root=join(import.meta.dirname,'🗑️generated'),lease=join(root,'bim-lock-continuation-owner');
 if(args[0]==='--select'){assert.ok(args.length===2,'Provide the exact reviewed source-run SHA-256');console.log(JSON.stringify({selectionPin:await publishBimContinuationSelectionV1(join(root,'bim-lock-continuation-selection.json'),join(import.meta.dirname,'bim-candidate-source-run.ts'),args[1]!)}));return;}
 const [watcher,anchorPin,...extra]=args;
 assert.ok(watcher&&anchorPin&&!extra.length,'Provide watcher ID and frozen anchor SHA-256');
 const runner=join(import.meta.dirname,'bim-candidate-source-run.ts'),anchorPath=join(root,'anw-source.json'),reportPath=join(root,'bim-lock-verification-frozen-anw-pre-landing.json'),sourcePath=join(root,'bim-candidate-source-release.json'),selectionPath=join(root,'bim-lock-continuation-selection.json');
 const controller=new AbortController(),signal=controller.signal,stop=()=>controller.abort(new Error('BIM continuation cancelled'));
 process.once('SIGINT',stop);process.once('SIGTERM',stop);
 const child=async(script:string,argv:string[])=>{signal.throwIfAborted();const processChild=spawn('repo',['tools','exec','--light','bun','--',join(import.meta.dirname,script),...argv],{signal,stdio:'inherit',env:{...process.env,SEMIO_LANGUAGE:'en'}});const code=await new Promise<number|null>((resolve,reject)=>{processChild.once('error',reject);processChild.once('close',resolve)});assert.equal(code,0,'Guarded BIM stage failed: '+script);};
 try{
  await withBimContinuationLeaseV1(lease,async()=>{
  const result=await runBimLockContinuationV1({watcher,anchorPin,signal},{
   async state(){const run=JSON.parse(await readFile(join(process.cwd(),'.cache/f/runs',watcher,'run.json'),'utf8'));assert.ok(run.id===watcher&&run.pid===Number(watcher.split('-')[1])&&typeof run.command==='string'&&run.command.includes('bim-native-lock-watch.ts 20261231T160934492Z-52946-eoa579 am anw '),'Unexpected lock watcher');return {state:run.state,exitCode:run.exitCode}},
   async anchor(){const bytes=await readFile(anchorPath);const row=JSON.parse(bytes.toString());assert.ok(row.schema==='semio.bim.frozen-lock-input/v1'&&row.stage==='am'&&row.output==='anw'&&[row.sourceCut,row.planPin,row.closure].every((v:string)=>digest.test(v)),'Invalid frozen anchor');return {pin:sha(bytes),sourceCut:row.sourceCut,planPin:row.planPin,closure:row.closure}},
   async selection(){let bytes:Buffer;try{bytes=await readFile(selectionPath)}catch(error){if((error as NodeJS.ErrnoException).code==='ENOENT')return undefined;throw error}const row=JSON.parse(bytes.toString());assert.ok(row.schema==='semio.bim.continuation-selection/v1'&&Object.keys(row).sort().join(',')==='runnerPin,schema'&&typeof row.runnerPin==='string','Malformed source selection');return {pin:sha(bytes),runnerPin:row.runnerPin}},
   async runnerPin(){return sha(await readFile(runner))},
   async report(anchor){let bytes:Buffer;try{bytes=await readFile(reportPath)}catch(error){if((error as NodeJS.ErrnoException).code==='ENOENT')return undefined;throw error}const row=JSON.parse(bytes.toString());assert.ok(row.mode==='pre-landing'&&row.frozenSourceCut===anchor.sourceCut&&row.planPin===anchor.planPin&&row.closure===anchor.closure&&Array.isArray(row.base)&&row.base.length===0&&row.lockDirectories?.[0]===join(root,'anw'),'Native lock report differs from anchor');assertApprovedBimLockReviewV1(row,row.reviewPin);return {pin:sha(bytes),reviewPin:row.reviewPin,accepted:row.accepted}},
   async wait(){await delay(15000,undefined,{signal})},
   async source(a,b,c){await child('bim-candidate-source-run.ts',[a,b,c]);return sha(await readFile(sourcePath))},
   async artifacts(pin){await child('bim-candidate-artifacts.ts',[pin])},
  });
  console.log(JSON.stringify({status:'candidate-artifacts-ready',...result}));
  });
 }finally{process.off('SIGINT',stop);process.off('SIGTERM',stop)}
}
if(import.meta.main)await main(process.argv.slice(2));
