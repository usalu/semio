import{test,expect}from"bun:test";
import{assertNativeSelectedDescriptorCustodyV1,lsofStderrIsUnrelatedMountWarningV1}from"../../🟦️.ts";
import corpus from"./🔣️.json"with{type:"json"};

const guard={selection:"filesystem"as const,pid:corpus.guard.pid,files:[{fd:corpus.guard.fd,path:corpus.guard.path,type:corpus.guard.type as"DIR"}]};
for(const row of corpus.cases)test("lsof stderr "+row.name+(row.accepted?" keeps":" refuses")+" the selected census",()=>{
 expect(lsofStderrIsUnrelatedMountWarningV1(row.stderr,[corpus.guard.path])).toBe(row.accepted);
 const observation={status:0,signal:null,reason:"exit"as const,stdout:corpus.stdout,stderr:row.stderr},check=()=>assertNativeSelectedDescriptorCustodyV1(observation,guard);
 if(row.accepted)expect(check).not.toThrow();else expect(check).toThrow("Complete selected Native descriptor inventory required");
});
test("an unrelated mount warning never rescues an incomplete census",()=>{
 const warning=corpus.cases[1]!.stderr;
 expect(()=>assertNativeSelectedDescriptorCustodyV1({status:1,signal:null,reason:"exit",stdout:corpus.stdout,stderr:warning},guard)).toThrow();
 expect(()=>assertNativeSelectedDescriptorCustodyV1({status:0,signal:null,reason:"timeout",stdout:corpus.stdout,stderr:warning},guard)).toThrow();
 expect(()=>assertNativeSelectedDescriptorCustodyV1({status:0,signal:null,reason:"exit",stdout:corpus.stdout.slice(0,-1),stderr:warning},guard)).toThrow();
 expect(()=>assertNativeSelectedDescriptorCustodyV1({status:0,signal:null,reason:"exit",stdout:"p9154\u0000cbun\u0000\n",stderr:warning},guard)).toThrow();
});
