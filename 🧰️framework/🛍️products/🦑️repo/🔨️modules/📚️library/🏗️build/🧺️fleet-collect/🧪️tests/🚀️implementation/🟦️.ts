/** 🚀️ Contract: the signed `implementation` class of `repo fleet collect` promotes the worker's live tree through the promote mode of its own `repo`, is never part of the routine classes, a dry run starts nothing, and a refused promotion fails the class with the promoter's words.
 * @see ../../🚀️implementation/🟦️.ts */
import{expect,test}from"bun:test";
import{FLEET_COLLECT_CLASSES_V1,FLEET_COLLECT_POLICY_V1 as P,createFleetCollectRequestV1}from"../../🟦️.ts";
import{collectImplementationV1,promotionReasonV1,realImplementationPortsV1,type ImplementationPortsV1}from"../../🚀️implementation/🟦️.ts";
import{realFleetCollectorsV1}from"../../🔌️real/🟦️.ts";

const signal=new AbortController().signal;
const ports=(code:number|null,tail:string,repo:string|undefined="/bin/repo"):ImplementationPortsV1&{calls:{program:string;args:readonly string[];environment:NodeJS.ProcessEnv}[]}=>{
 const calls:{program:string;args:readonly string[];environment:NodeJS.ProcessEnv}[]=[];
 return{calls,repo:()=>repo,start:async(program,args,environment)=>{calls.push({program,args,environment});return{code,tail};}};
};

test("the class is requestable, known to the worker and never part of the routine classes",()=>{
 expect(FLEET_COLLECT_CLASSES_V1).toContain("implementation");
 expect((P.classes as readonly string[]).includes("implementation")).toBe(false);
 expect(Object.keys(realFleetCollectorsV1({root:"/w",environment:{}}))).toContain("implementation");
 expect(createFleetCollectRequestV1({requester:"g1-m01",target:"g1-m17",classes:["implementation"],dryRun:false,nowMs:1}).classes).toEqual(["implementation"]);
 expect(()=>createFleetCollectRequestV1({requester:"g1-m01",target:"g1-m17",classes:["implementations"],dryRun:false,nowMs:1})).toThrow();
});

test("a run starts the worker's repo in promote mode with nothing but the declared arguments and succeeds on exit 0",async()=>{
 const fake=ports(0,"Promoted the sealed snapshot abc");const lines:string[]=[];
 const outcome=await collectImplementationV1("/w",fake,{dryRun:false,signal,report:line=>lines.push(line),environment:{PATH:"/x",SEMIO_REPO_SEAL:"live"}});
expect(outcome).toEqual({bytes:0,kept:[{reason:"promotion-output",count:1,bytes:0}],keptItems:[{path:"Promoted the sealed snapshot abc",bytes:0,reason:"promotion-output"}]});
 expect(fake.calls).toHaveLength(1);
 expect(fake.calls[0]!.program).toBe("/bin/repo");expect(fake.calls[0]!.args).toEqual(P.implementation.arguments);
 expect(fake.calls[0]!.environment.SEMIO_REPO_SEAL).toBe("promote");expect(fake.calls[0]!.environment.PATH).toBe("/x");
 expect(lines.join("\n")).toContain("Promoted");
});

test("a dry run starts nothing; a refused promotion, a failed start and a missing binary fail the class",async()=>{
 const dry=ports(0,"");
 expect(await collectImplementationV1("/w",dry,{dryRun:true,signal,report:()=>{},environment:{}})).toEqual({bytes:0});expect(dry.calls).toHaveLength(0);
 await expect(collectImplementationV1("/w",ports(1,"Not promoted: the candidate failed"),{dryRun:false,signal,report:()=>{},environment:{}})).rejects.toThrow("Not promoted: the candidate failed");
 await expect(collectImplementationV1("/w",ports(null,"spawn failed"),{dryRun:false,signal,report:()=>{},environment:{}})).rejects.toThrow("null");
 await expect(collectImplementationV1("/w",{...ports(0,""),repo:()=>undefined},{dryRun:false,signal,report:()=>{},environment:{}})).rejects.toThrow("repo");
});

test("a failed promotion carries its own refusal, not the per-entry progress lines that follow it",async()=>{
 const refusal="[implementation] The promotion of the live tree failed (self-check exited with 1: replica/texts/🔣️.json: languages must be a non-empty list of names); running the last sealed snapshot.";
 const tail=["[implementation] Promoting the live tree to a sealed snapshot of 🚪️entry/🟦️.ts.",refusal,"[capacity] waiting 12s for run: memory pressure is raised",...["ledger","task","cache"].map(name=>`[implementation] Promoting the live tree to a sealed snapshot of ${name}/🟦️.ts.`).concat("x".repeat(400).split("").map(()=>"[implementation] Waiting for the promotion that process 1 runs (1 s)."))].join("\n");
 expect(promotionReasonV1(tail)).toBe(refusal);
 await expect(collectImplementationV1("/w",ports(1,tail),{dryRun:false,signal,report:()=>{},environment:{}})).rejects.toThrow("languages must be a non-empty list of names");
 expect(promotionReasonV1("[implementation] Promoting the live tree to a sealed snapshot of a.")).toBe("[implementation] Promoting the live tree to a sealed snapshot of a.");
 expect(promotionReasonV1("y".repeat(5000)).length).toBe(P.implementation.reasonCharacters+1);
});

test("a resolved pointer move is not the reason of a failure and the decisive refusal comes first",()=>{
 const moved="[implementation] The pointer moved while the candidate 40481e904be2 was tested; the files the peer changed are already in it (1) or outside what was tested (0), so it is committed behind the peer's snapshot without running the suites again.";
 const adopted="[implementation] The pointer moved while the candidate 4048 was tested, to the snapshot 5a5a, which was captured after it; that snapshot is the result and nothing is moved.";
 const refusal="[implementation] Not promoted: partition group could not be admitted.";
 expect(promotionReasonV1([moved,adopted,refusal].join("\n"))).toBe(refusal);
 const real="[implementation] The pointer moved while the candidate 4048 was tested (intersects): 2 files the peer changed are in the tested tree with other content, first a.ts; the candidate must be tested again.";
 expect(promotionReasonV1([moved,real,refusal].join("\n")).startsWith(refusal)).toBe(true);expect(promotionReasonV1([moved,real,refusal].join("\n"))).toContain("the candidate must be tested again");
});

test("a replica that applies nothing is named in the answer, so a promotion that finds nothing new says why; a healthy replica adds nothing",async()=>{
 const behind={...ports(0,""),replica:()=>({incoming:404,failures:[{kind:"journal",count:451}]})};
 const outcome=await collectImplementationV1("/w",behind,{dryRun:false,signal,report:()=>{},environment:{}});
 expect(outcome.kept).toEqual([{reason:"replica-behind",count:1,bytes:0}]);
 expect(outcome.keptItems?.[0]?.reason).toBe("replica-behind");expect(outcome.keptItems?.[0]?.path).toContain("404 queued events");expect(outcome.keptItems?.[0]?.path).toContain("journal x451");
 const healthy={...ports(0,"Promoted the sealed snapshot abc"),replica:()=>({incoming:0,failures:[]})};
 expect((await collectImplementationV1("/w",healthy,{dryRun:false,signal,report:()=>{},environment:{}})).kept).toEqual([{reason:"promotion-output",count:1,bytes:0}]);
 expect((await collectImplementationV1("/w",{...ports(0,""),replica:()=>undefined},{dryRun:false,signal,report:()=>{},environment:{}})).kept).toEqual([]);
});

test("the recent errors of a replica that applies nothing are named with their words, bounded; a healthy replica names none",async()=>{
 const errors=[...Array.from({length:12},(_,index)=>({key:`error:path${index}`,message:`EACCES ${"x".repeat(400)}`}))];
 const behind={...ports(0,""),replica:()=>({incoming:5,failures:[{kind:"error",count:12}]}),errors:()=>errors};
 const outcome=await collectImplementationV1("/w",behind,{dryRun:false,signal,report:()=>{},environment:{}});
 expect(outcome.kept).toEqual([{reason:"replica-behind",count:1,bytes:0},{reason:"replica-error",count:8,bytes:0}]);
 const rows=(outcome.keptItems??[]).filter(row=>row.reason==="replica-error");
 expect(rows.length).toBe(8);expect(rows[0]!.path.startsWith("error:path0: EACCES")).toBe(true);expect(rows[0]!.path.length).toBeLessThanOrEqual(364);
 const healthy={...ports(0,"Promoted the sealed snapshot abc"),replica:()=>({incoming:0,failures:[]}),errors:()=>errors};
 expect((await collectImplementationV1("/w",healthy,{dryRun:false,signal,report:()=>{},environment:{}})).kept).toEqual([{reason:"promotion-output",count:1,bytes:0}]);
});

test.skipIf(process.platform==="win32")("an aborted launcher waits for its child to close before answering",async()=>{
 const controller=new AbortController(),ports=realImplementationPortsV1(()=>process.execPath,process.cwd()),started=Date.now();
 const pending=ports.start(process.execPath,["-e",'process.on("SIGTERM",()=>setTimeout(()=>process.exit(17),400));setInterval(()=>{},1000)'],process.env,controller.signal,5000);
 setTimeout(()=>controller.abort(),700);const result=await pending;
 expect(Date.now()-started).toBeGreaterThanOrEqual(1000);expect(result.code).toBeNull();
});
