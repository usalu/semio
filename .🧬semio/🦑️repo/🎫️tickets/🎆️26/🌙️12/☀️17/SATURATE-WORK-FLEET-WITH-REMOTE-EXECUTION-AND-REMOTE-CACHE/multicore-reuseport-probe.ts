const port=Number(process.argv[2]??17110),counts=[0,0,0];
const servers=[0,1,2].map(index=>Bun.serve({port,hostname:"127.0.0.1",reusePort:true,fetch:()=>{counts[index]++;return new Response("x");}}));
await Promise.all(Array.from({length:300},async()=>{const response=await fetch(`http://127.0.0.1:${port}/`,{headers:{connection:"close"}});await response.text();}));
console.log(process.platform,JSON.stringify(counts));
for(const server of servers)server.stop(true);
