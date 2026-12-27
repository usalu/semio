/** 🎯️ Contract: a command with several targets is asked as separate plans of one batch and the answers merge into exactly the combined plan; the independent CPython walk of the dependency graph gives the same order for random worlds; the plans are asked at most four at once, a failing plan ends the others and its error is thrown unchanged, a cancellation reaches every plan, answers that disagree fall back to the combined request, and the progress lines of the plans are passed on once.
 * @see ../🟦️.ts
 * @see ../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {PER_TARGET_POLICY_V1,mergeTargetPlansV1,newBatchTokenV1,perTargetTextV1,requestPerTargetPlansV1,splitTargetsV1,type PlanAnswerV1,type TargetAskV1} from "../🟦️.ts";

type World={tasks:{id:string;dependsOn:string[]}[];targets:string[]};
const random=(seed:number)=>()=>{seed=(seed*1664525+1013904223)%4294967296;return seed/4294967296;};
function world(next:()=>number):World{
 const count=3+Math.floor(next()*14),ids=Array.from({length:count},(_,at)=>"p"+Math.floor(at/3)+":t"+at%3),tasks=ids.map((id,at)=>({id,dependsOn:ids.slice(0,at).filter(()=>next()<0.25)}));
 const targets=[...new Set(Array.from({length:2+Math.floor(next()*5)},()=>ids[Math.floor(next()*count)]!))];
 return{tasks,targets};
}
const answerOf=(source:World,target:string,extra:Partial<PlanAnswerV1["reply"]>={},pid=1):PlanAnswerV1=>{
 const deps=new Map(source.tasks.map(task=>[task.id,task.dependsOn])),order:string[]=[],seen=new Set<string>();
 const visit=(id:string):void=>{if(seen.has(id))return;seen.add(id);for(const dep of [...deps.get(id)!].sort())visit(dep);order.push(id);};
 visit(target);
 return{reply:{slice:{hash:"s".repeat(64),size:1},revision:"r".repeat(64),cacheHits:order.length,...extra},welcome:{service:{pid}},plan:{tasks:order.map(id=>({id,dependsOn:[...deps.get(id)!].sort(),stale:id.endsWith("t0"),key:"k"+id}))}};
};
const pause=(milliseconds:number)=>new Promise<void>(done=>setTimeout(done,milliseconds));

test("repeated observed work reaches the caller while quiet repeats are suppressed",async()=>{
 const source:World={tasks:[{id:"a:t0",dependsOn:[]},{id:"b:t0",dependsOn:[]}],targets:["a:t0","b:t0"]},seen:boolean[]=[];
 await requestPerTargetPlansV1({targets:source.targets,maximumConcurrent:1,onProgress:frame=>seen.push(frame.observed===true),ask:async request=>{for(const observed of [false,false,true,true,false])request.onProgress({phase:"slice",message:{en:"waiting"},observed});return answerOf(source,request.targets[0]!);}});
 expect(seen).toEqual([false,true,true,true,true]);
});

test("the split rules: two targets or more, never a roster, each target once",()=>{
 expect(PER_TARGET_POLICY_V1).toEqual({minimumTargets:2,maximumTargets:16,maximumConcurrent:4});
 expect(splitTargetsV1(["a:build"])).toBeUndefined();
 expect(splitTargetsV1(["a:build","a:build"])).toBeUndefined();
 expect(splitTargetsV1(["a:build","*:*"])).toBeUndefined();
 expect(splitTargetsV1(["a:build","b:build","a:build"])).toEqual(["a:build","b:build"]);
 expect(splitTargetsV1(Array.from({length:16},(_,at)=>"p"+at+":build"))?.length).toBe(16);
 expect(splitTargetsV1(Array.from({length:17},(_,at)=>"p"+at+":build"))).toBeUndefined();
 expect(newBatchTokenV1()).toMatch(/^[A-Za-z0-9_-]{8,32}$/u);
});

test("the merged tasks of 120 random worlds equal the walk of the independent CPython model, and the stale marks and keys stay",()=>{
 const next=random(7),worlds=Array.from({length:120},()=>world(next));
 const oracle=JSON.parse(Bun.spawnSync(["python3","-I",fileURLToPath(new URL("./🐍️oracle.py",import.meta.url))],{stdin:Buffer.from(JSON.stringify(worlds))}).stdout.toString()) as string[][];
 for(const [at,source] of worlds.entries()){
  const answers=source.targets.map(target=>answerOf(source,target)),result=mergeTargetPlansV1(source.targets,answers);
  expect("merged" in result).toBe(true);
  const merged=(result as {merged:PlanAnswerV1}).merged;
  expect(merged.plan.tasks.map(task=>task.id)).toEqual(oracle[at]!);
  expect(merged.reply.plan).toEqual({tasks:merged.plan.tasks});
  for(const task of merged.plan.tasks)expect([task.stale,task.key]).toEqual([task.id.endsWith("t0"),"k"+task.id]);
 }
});

test("answers that disagree are never merged: slice, revision, manifest, pin, service and a task of two answers",()=>{
 const source:World={tasks:[{id:"a:t0",dependsOn:[]},{id:"b:t1",dependsOn:["a:t0"]}],targets:["a:t0","b:t1"]},make=(extra:Partial<PlanAnswerV1["reply"]>,pid=1)=>[answerOf(source,"a:t0"),answerOf(source,"b:t1",extra,pid)];
 expect(mergeTargetPlansV1(source.targets,make({slice:{hash:"x".repeat(64),size:1}}))).toEqual({disagree:"slice"});
 expect(mergeTargetPlansV1(source.targets,make({revision:"q".repeat(64)}))).toEqual({disagree:"revision"});
 expect(mergeTargetPlansV1(source.targets,make({manifest:"m"}))).toEqual({disagree:"manifest"});
 expect(mergeTargetPlansV1(source.targets,make({pin:{version:1,revision:"r",holder:"h",expiresMs:5}}))).toEqual({disagree:"pin"});
 expect(mergeTargetPlansV1(source.targets,make({},2))).toEqual({disagree:"service"});
 const moved=[answerOf(source,"a:t0"),answerOf(source,"b:t1")];(moved[1]!.plan.tasks as any)[0]={...moved[1]!.plan.tasks[0]!,key:"other"};
 expect(mergeTargetPlansV1(source.targets,moved)).toEqual({disagree:"task a:t0"});
 expect(mergeTargetPlansV1(source.targets,[])).toEqual({disagree:"count"});
});

test("the pin that expires first is kept",()=>{
 const source:World={tasks:[{id:"a:t0",dependsOn:[]},{id:"b:t0",dependsOn:[]}],targets:["a:t0","b:t0"]},pin=(expiresMs:number)=>({version:1 as const,revision:"r",holder:"h",expiresMs});
 const result=mergeTargetPlansV1(source.targets,[answerOf(source,"a:t0",{pin:pin(90)}),answerOf(source,"b:t0",{pin:pin(40)})]) as {merged:PlanAnswerV1};
 expect(result.merged.reply.pin?.expiresMs).toBe(40);
});

function service(source:World,options:{fail?:string;revision?:(target:string)=>string;delay?:number}={}){
 const asked:{targets:readonly string[];batch?:string;aborted:()=>boolean}[]=[];let live=0,peak=0;
 const ask=async(request:TargetAskV1<{phase?:string;message?:Record<string,string>}>):Promise<PlanAnswerV1>=>{
  asked.push({targets:request.targets,...request.batch===undefined?{}:{batch:request.batch},aborted:()=>request.signal.aborted});live++;peak=Math.max(peak,live);
  try{
   request.onProgress({phase:"load",message:{en:"reading",de:"lese"}});
   await new Promise<void>((done,fail)=>{const timer=setTimeout(done,request.targets[0]===options.fail?5:options.delay??10);request.signal.addEventListener("abort",()=>{clearTimeout(timer);fail(request.signal.reason??new Error("aborted"));},{once:true});});
   if(request.targets.length===1&&request.targets[0]===options.fail)throw Object.assign(new Error("unknown target"),{code:"unknown-target"});
   const target=request.targets.length===1&&request.targets[0]!=="*:*"?request.targets[0]!:undefined;
   if(target!==undefined)return answerOf(source,target,options.revision?{revision:options.revision(target)}:{});
   const names=request.targets.includes("*:*")?source.tasks.map(task=>task.id):request.targets,all=names.map(item=>answerOf(source,item)),merged=mergeTargetPlansV1(names,all) as {merged:PlanAnswerV1};return merged.merged;
  }finally{live--;}
 };
 return{ask,asked,peak:()=>peak};
}

const big:World={tasks:Array.from({length:12},(_,at)=>({id:"p"+at+":build",dependsOn:at===0?[]:[...new Set([at-1,Math.floor(at/2)])].filter(other=>other<at).map(other=>"p"+other+":build")})),targets:Array.from({length:9},(_,at)=>"p"+(at+3)+":build")};

test("nine targets are asked as nine single-target plans of one batch, at most four at once, and merge into the combined plan; the progress line comes once",async()=>{
 const{ask,asked,peak}=service(big),frames:unknown[]=[],notices:string[]=[];
 const result=await requestPerTargetPlansV1({targets:big.targets,ask,onProgress:frame=>frames.push(frame),notice:line=>notices.push(line)});
 expect(asked.length).toBe(9);
 expect(new Set(asked.map(row=>row.batch)).size).toBe(1);
 expect(asked.every(row=>row.targets.length===1)).toBe(true);
 expect(peak()).toBeLessThanOrEqual(4);
 expect(frames.length).toBe(1);
 const combined=(mergeTargetPlansV1(big.targets,big.targets.map(target=>answerOf(big,target))) as {merged:PlanAnswerV1}).merged;
 expect(result.plan.tasks).toEqual(combined.plan.tasks);
 expect(notices).toEqual([perTargetTextV1("split",{targets:9})]);
 expect(notices[0]).toBe("Planning 9 targets one by one, the graph service shares the read. / 9 Ziele werden einzeln geplant, der Graphdienst teilt das Lesen.");
});

test("one target and a roster are one combined ask without a batch",async()=>{
 const{ask,asked}=service(big);
 await requestPerTargetPlansV1({targets:[big.targets[0]!],ask});
 expect(asked.map(row=>[row.targets.length,row.batch])).toEqual([[1,undefined]]);
 const roster=service(big);
 await requestPerTargetPlansV1({targets:["*:*"],ask:roster.ask});
 expect(roster.asked.map(row=>[row.targets,row.batch])).toEqual([[["*:*"],undefined]]);
});

test("a failing plan ends the others and its error comes out unchanged, whichever target failed first",async()=>{
 const{ask,asked}=service(big,{fail:big.targets[2]!,delay:80});
 const error=await requestPerTargetPlansV1({targets:big.targets,ask}).then(()=>undefined,reason=>reason as {code?:string;message:string});
 expect(error?.code).toBe("unknown-target");
 await pause(30);
 expect(asked.length).toBe(4);
 expect(asked.filter(row=>row.aborted()).length).toBe(4);
});

test("a cancellation reaches every plan that runs and none starts afterwards",async()=>{
 const{ask,asked}=service(big,{delay:200}),controller=new AbortController();
 const running=requestPerTargetPlansV1({targets:big.targets,ask,signal:controller.signal});
 await pause(30);controller.abort(new Error("stopped"));
 await expect(running).rejects.toThrow("stopped");
 await pause(30);
 expect(asked.length).toBe(4);
 expect(asked.every(row=>row.aborted())).toBe(true);
});

test("answers that disagree fall back to the combined request, told in both languages",async()=>{
 const{ask,asked}=service(big,{revision:target=>target===big.targets[4]?"z".repeat(64):"r".repeat(64)}),notices:string[]=[];
 const result=await requestPerTargetPlansV1({targets:big.targets,ask,notice:line=>notices.push(line)});
 expect(asked.length).toBe(10);
 expect(asked[9]!.targets).toEqual(big.targets);
 expect(asked[9]!.batch).toBeUndefined();
 expect(notices[1]).toBe("The plans of the targets do not agree (revision); asking for the combined plan. / Die Pläne der Ziele stimmen nicht überein (revision); der gemeinsame Plan wird angefragt.");
 expect(result.plan.tasks.length).toBeGreaterThan(0);
});
