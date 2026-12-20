test("`repo replica conflicts`, `touch` and `status` name a worker whose conflict ledger is under pressure or at the hard limit, in both languages",async()=>{
 const store=temp("store"),a=machine("a",store),b=machine("b",store);
 write(a,".gitignore",".cache/\n.git/\n");
 await seedV1(a.options);await joinV1(b.options);
 const one=(origin:string)=>({path:"x.txt",loserOrigin:origin,loserSha256:sha(origin),loserBytes:1,retrievable:false,winnerOrigin:"a",winnerHlc:"1700000000000-000000-a",winnerOperation:"put" as const,winnerSha256:null,atMs:1});
 for(const [origin,count] of [["r",conflictHardLimitV1],["s",conflictLimitV1+7]] as const){
  mkdirSync(join(store,"v1","origins",origin),{recursive:true});
  writeFileSync(join(store,"v1","origins",origin,"conflicts.json"),ledgerTextV1(origin,[one(origin)],-1,count));
 }
 const run=async(args:string[],language:"en"|"de")=>{
  const lines:string[]=[],notices:string[]=[],result=await runReplicaCommandV1([...args,"--language",language],{root:b.options.worktree,environment:{},signal:new AbortController().signal,write:line=>lines.push(line),notice:line=>notices.push(line)});
  return {code:result.exitCode,lines,text:notices.join("\n")};
 };
 const common=["--worktree",b.options.worktree,"--store",store];
 for(const verb of [["conflicts"],["touch","c.txt"],["status"]]){
  const flags=verb[0]==="touch"?common.slice(0,2):common,english=(await run([...verb,...flags],"en")).text,german=(await run([...verb,...flags],"de")).text;
  expect(english,verb.join(" ")).toContain("conflict ledger of r holds 5000 unacknowledged lost edits (limit 5000)");
  expect(english,verb.join(" ")).toContain("conflict ledger of s holds 1007 unacknowledged lost edits (soft limit 1000, hard limit 5000)");
  expect(german,verb.join(" ")).toContain("Konfliktbuch von r enthält 5000 nicht quittierte");
 }
 expect((await run(["conflicts","--json",...common],"en")).text).not.toContain("conflict ledger of");
});
