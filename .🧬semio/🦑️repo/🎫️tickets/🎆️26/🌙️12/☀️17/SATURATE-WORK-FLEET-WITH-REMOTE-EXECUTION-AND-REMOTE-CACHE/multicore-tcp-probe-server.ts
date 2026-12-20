const ports=new Set<string>();let requests=0;
const server=Bun.serve({port:Number(process.argv[2]),hostname:"127.0.0.1",idleTimeout:60,fetch:(request,srv)=>{const ip=srv.requestIP(request);ports.add(ip?.port+"");requests++;return new Response("n\n",{status:404});}});
setTimeout(()=>{console.log(JSON.stringify({requests,connections:ports.size}));process.exit(0);},Number(process.argv[3])*1000);
