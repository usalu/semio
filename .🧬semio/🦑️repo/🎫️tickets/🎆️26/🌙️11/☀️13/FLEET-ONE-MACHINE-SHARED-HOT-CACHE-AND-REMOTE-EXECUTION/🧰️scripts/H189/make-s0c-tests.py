"""H189: adapts and extends the land tests inside SP/H189/s0c (run after make-s0c.py). usage: python3 make-s0c-tests.py <SP>"""
import sys
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/"
p=sys.argv[1]+"/H189/s0c/tree/"+L+"🧪️tests/🟦️.ts";s=open(p,encoding="utf8").read()
def rep(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a[:70]);s=s.replace(a,b)
rep("landFailedTestNamesV1,landDanglingImportsV1","landFailedTestNamesV1,landTestFilesV1,landTestRowsV1,landDanglingImportsV1")
rep('expect(green.status).toBe("landed");expect(calls).toEqual(["overlay","live","live"]);','expect(green.status).toBe("landed");expect(calls).toEqual(["overlay","live"]);')
i=s.index('test("a test bound to the live workspace is deferred');j=s.index("}));",i)
block=s[i:j]
a=' const red=await landRunV1(env.root,request(env.stage,{outage:true}),{...stub,tests:async req=>req.overlay===env.root?{passed:false,lines:["lib/🧪️tests/🟦️.ts: failed"],failures:[{file:"lib/🧪️tests/🟦️.ts",names:["n"],detail:"d"}]}:bound(),cacheDirectory:env.cache,now:inSlot},env.limits);\n expect(red.status).toBe("failed");'
assert a in block
nb=block.replace(a,' const redCalls:string[]=[];\n const red=await landRunV1(env.root,request(env.stage,{outage:true}),{...stub,tests:async req=>{redCalls.push(req.overlay===env.root?"live":"overlay");return req.overlay===env.root?{passed:false,lines:["lib/🧪️tests/🟦️.ts: failed"],failures:[{file:"lib/🧪️tests/🟦️.ts",names:["n"],detail:"d"}]}:bound();},cacheDirectory:env.cache,now:inSlot},env.limits);\n expect(redCalls).toEqual(["overlay","live"]);expect(red.status).toBe("failed");')
s=s[:i]+nb+s[j:]
rep('await landRunV1(env.root,request(env.stage,{outage:true},"check"),{...stub,tests:async req=>{seen.push(','await landRunV1(env.root,request(env.stage,{outage:true}),{...stub,tests:async req=>{seen.push(')
s+='''

const document=(files:readonly Record<string,unknown>[])=>JSON.stringify({version:1,status:"passed",files},null,2).split("\\n");

test("a test file with unmet declared needs is not verified: neither passed nor failed, named with what is missing",()=>{
 const rows=landTestRowsV1({files:[{file:"a.ts",status:"passed"},{file:"n.ts",status:"skipped",error:"rust, memory-headroom",unverified:[{kind:"tool",id:"rust"}]},{file:"f.ts",status:"failed",error:"x",tail:"(fail) t one [3ms]\\n(fail) t two"},{file:"b.ts",status:"failed",tail:"must be a real directory, not a symbolic link"}]},policy);
 expect(rows.notVerified).toEqual([{file:"n.ts",missing:"rust, memory-headroom"}]);
 expect(rows.failures.map(row=>[row.file,row.names,row.bound])).toEqual([["f.ts",["t one","t two"],false],["b.ts",[],true]]);
 expect(rows.lines.length).toBe(2);expect(rows.lines.join("\\n")).not.toContain("n.ts");
});

test("the test run of the gates runs every file once, stops a file that waits for a capacity grant past the declared bound with the wait named, never stops a file that runs long, and keeps not-verified files apart",scratch(async directory=>{
 const calls:string[]=[],run=(async(_root:string,args:readonly string[],_environment:NodeJS.ProcessEnv,write:(line:string)=>void)=>{
  const file=args.at(-1)!;calls.push(file);
  if(file==="stuck.ts"){process.stderr.write("[capacity] waiting 12s for cargo-orchestration: memory pressure is raised\\n");return new Promise<number>(()=>{});}
  if(file==="slow.ts"){process.stderr.write("[capacity] waiting 0s for cargo-orchestration\\n[capacity] admitted cargo-orchestration: 1 job(s)\\n");await new Promise(accept=>setTimeout(accept,120));}
  for(const line of document([file==="n.ts"?{file,status:"skipped",error:"memory-headroom",unverified:[{kind:"condition",id:"memory-headroom"}]}:{file,status:"passed"}]))write(line);
  return 0;
 }) as unknown as NonNullable<Parameters<typeof landTestFilesV1>[1]>["run"];
 const outcome=await landTestFilesV1({overlay:directory,files:["ok.ts","n.ts","slow.ts","stuck.ts","later.ts"]},{run,grantWaitMs:30});
 expect(calls).toEqual(["ok.ts","n.ts","slow.ts","stuck.ts","later.ts"]);
 expect(outcome.passed).toBe(false);expect(outcome.failures).toEqual([]);
 expect(outcome.notVerified).toEqual([{file:"n.ts",missing:"memory-headroom"}]);
 expect(outcome.expired?.map(row=>row.file)).toEqual(["stuck.ts"]);expect(outcome.expired![0]!.holder).toContain("waiting 12s for cargo-orchestration");
 const only=await landTestFilesV1({overlay:directory,files:["n.ts"]},{run,grantWaitMs:30});
 expect(only.passed).toBe(true);expect(only.notVerified?.length).toBe(1);
}));

test("not verified files are shown in the gate lines, kept in the result record and written to the landings entry in both languages",scratch(async directory=>{
 for(const language of ["en","de"] as const){
  const env=mini(join(directory,language));
  write(env.root,"lib/a.ts","export const a=1;\\n");write(env.root,"lib/🧪️tests/🟦️.ts","x");
  stageEdit(env,{"lib/a.ts":"export const a=2;\\n"});
  const result=await landRunV1(env.root,{...request(env.stage,{outage:true}),language},{...stub,tests:async()=>({passed:true,lines:[],notVerified:[{file:"lib/🧪️tests/🟦️.ts",missing:"memory-headroom"}]}),cacheDirectory:env.cache,now:inSlot},env.limits);
  expect(result.status,result.reason).toBe("landed");
  const gate=result.gates.find(row=>row.id==="tests")!;
  expect(gate.status).toBe("passed");expect(gate.notVerified).toEqual(["lib/🧪️tests/🟦️.ts"]);expect(gate.detail.join("\\n")).toContain("memory-headroom");
  expect(landResultProblemsV1(result)).toEqual([]);
  expect(read(env.root,"landings.md")).toContain(language==="en"?"tests passed (not verified: lib/🧪️tests/🟦️.ts)":"tests passed (nicht verifiziert: lib/🧪️tests/🟦️.ts)");
 }
}));
'''
open(p,"w",encoding="utf8").write(s)
