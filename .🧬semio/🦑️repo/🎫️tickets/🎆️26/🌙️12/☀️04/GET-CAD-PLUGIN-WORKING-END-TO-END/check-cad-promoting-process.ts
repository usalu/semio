const rootPid=Number(Bun.argv[2]);
const ps=Bun.spawn(["/bin/ps","-axo","pid=,ppid=,etime=,%cpu=,rss=,command="],{stdout:"pipe",stderr:"pipe"});
const output=await new Response(ps.stdout).text();if(await ps.exited)throw Error("process listing failed");
const rows=output.split("\n").flatMap(line=>{const m=line.match(/^\s*(\d+)\s+(\d+)\s+(\S+)\s+(\S+)\s+(\d+)\s+(.*)$/);return m?[{pid:Number(m[1]),parent:Number(m[2]),age:m[3],cpu:m[4],rssMiB:Math.round(Number(m[5])/1024),command:m[6]?.slice(0,320)}]:[]});
const owned=new Set([rootPid]);for(let i=0;i<8;i++)for(const r of rows)if(owned.has(r.parent))owned.add(r.pid);
for(const r of rows)if(owned.has(r.pid))console.log(JSON.stringify(r));
