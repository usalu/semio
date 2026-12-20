import {expect,test} from "bun:test";

type Row={requests:number;errors:number;p50:number;p95:number;p99:number;max:number;sockets:number|null};

async function trial(mode:"pool"|"fetch",processes:number,workers:number,seconds:number):Promise<Row&{connections:number;processes:number}>{
 const server=Bun.spawn(["bun",`${import.meta.dir}/server.ts`],{stdout:"pipe",stderr:"inherit"});
 const first=await server.stdout.getReader().read(),base=`http://127.0.0.1:${(JSON.parse(new TextDecoder().decode(first.value)) as {port:number}).port}`;
 const clients=Array.from({length:processes},()=>Bun.spawn(["bun",`${import.meta.dir}/client.ts`,base,mode,String(workers),String(seconds)],{stdout:"pipe",stderr:"inherit"}));
 const rows=await Promise.all(clients.map(async child=>{const text=await new Response(child.stdout).text();await child.exited;return JSON.parse(text) as Row;}));
 const connections=((await (await fetch(base+"/__connections")).json()) as {connections:number}).connections;
 server.kill();
 const sum=rows.reduce((total,row)=>total+row.requests,0);
 const worst=(key:"p50"|"p95"|"p99"|"max"):number=>Math.max(...rows.map(row=>row[key]));
 return {requests:sum,errors:rows.reduce((total,row)=>total+row.errors,0),p50:worst("p50"),p95:worst("p95"),p99:worst("p99"),max:worst("max"),sockets:rows.reduce((total,row)=>total+(row.sockets??0),0),connections,processes};
}

/** 🔌️ Contract (the measurement behind the fix): 300 workers (3 client processes with 100 each) hammer one server with signed-shaped cache calls (reads that miss, writes of 2 KiB). With the keep-alive pool the server sees at most one bounded set of connections per client process, no request fails and the 99th percentile stays far below the seconds that Bun's own `fetch` showed against the same listen queue. Bun's `fetch` numbers of the same run are printed, not asserted: they depend on the machine's listen queue (`kern.ipc.somaxconn`). */
test("300 concurrent workers: the pool keeps connections bounded and p99 low",async()=>{
 const pool=await trial("pool",3,100,6),plain=await trial("fetch",3,100,6);
 console.log(JSON.stringify({pool,bunFetch:plain}));
 expect(pool.errors).toBe(0);
 expect(pool.requests).toBeGreaterThan(1000);
 expect(pool.connections).toBeLessThanOrEqual(3*128);
 expect(pool.p99).toBeLessThan(1500);
 expect(pool.connections).toBeLessThanOrEqual(plain.connections);
},120000);
