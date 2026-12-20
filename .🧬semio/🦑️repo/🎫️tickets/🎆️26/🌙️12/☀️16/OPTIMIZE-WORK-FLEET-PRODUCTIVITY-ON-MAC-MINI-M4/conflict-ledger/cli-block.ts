test("`repo replica conflicts` lists, shows and acknowledges the records of a Rust worker in both languages, and says when its ledger is under pressure",async()=>{
 const store=temp("store"),a=machine("a",store),b=machine("b",store);
 write(a,".gitignore",".cache/\n.git/\n");
 await seedV1(a.options);await joinV1(b.options);
 const lostText="bytes a rust worker lost",lostSha=sha(lostText);
 const record={path:"deep/r.txt",loserOrigin:"r",loserSha256:lostSha,loserBytes:lostText.length,retrievable:true,winnerOrigin:"a",winnerHlc:"1700000000000-000000-a",winnerOperation:"put" as const,winnerSha256:sha("winner"),atMs:1_700_000_000_500,reason:"stale-file" as const};
 mkdirSync(join(store,"v1","origins","r"),{recursive:true});mkdirSync(join(store,"v1","blobs",lostSha.slice(0,2)),{recursive:true});
 writeFileSync(join(store,"v1","blobs",lostSha.slice(0,2),lostSha),lostText);
 writeFileSync(join(store,"v1","origins","r","conflicts.json"),ledgerTextV1("r",[record],-1,conflictLimitV1+1));
 expect(await conflictPressureV1(store)).toEqual([{originId:"r",pressure:{unacknowledged:conflictLimitV1+1,soft:conflictLimitV1,hard:conflictHardLimitV1,full:false}}]);
 const run=async(args:string[],language:"en"|"de")=>{
  const lines:string[]=[],notices:string[]=[],result=await runReplicaCommandV1([...args,"--language",language],{root:b.options.worktree,environment:{},signal:new AbortController().signal,write:line=>lines.push(line),notice:line=>notices.push(line)});
  return {code:result.exitCode,lines,text:notices.join("\n")};
 };
 const common=["--worktree",b.options.worktree,"--store",store];
 expect((await run(["conflicts",...common],"en")).text).toContain("deep/r.txt: r lost against a (put)");
 expect((await run(["conflicts",...common],"de")).text).toContain("deep/r.txt: r unterlag a (put)");
 expect(JSON.parse((await run(["conflicts","--json",...common],"en")).lines[0]!)).toEqual([record]);
 expect((await run(["conflicts","--loser","r",...common],"en")).text).toContain(lostSha.slice(0,12));
 const out=join(temp("shown"),"lost.txt");
 expect((await run(["conflicts","--show",lostSha,"--out",out,...common],"en")).code).toBe(0);
 expect(readFileSync(out,"utf8")).toBe(lostText);
 expect((await run(["conflicts","--ack",...common],"de")).text).toContain("Konflikte quittiert");
}
);
