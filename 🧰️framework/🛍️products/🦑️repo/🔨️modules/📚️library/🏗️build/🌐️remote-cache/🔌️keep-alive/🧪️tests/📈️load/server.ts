const peers=new Set<string>(),delay=Number(process.argv[2]??0);
const server=Bun.serve({port:0,hostname:"127.0.0.1",async fetch(request,self){
 const url=new URL(request.url);
 if(url.pathname==="/__connections")return Response.json({connections:peers.size});
 const peer=self.requestIP(request);if(peer!==null)peers.add(peer.address+":"+peer.port);
 if(delay>0)await new Promise(resolve=>setTimeout(resolve,delay));
 return new Response(request.method==="PUT"?"stored\n":"Not found\n",{status:request.method==="PUT"?200:404});
}});
console.log(JSON.stringify({port:server.port}));
