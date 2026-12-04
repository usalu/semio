const events: string[] = [];
const workerHook = `for (const method of ["log","debug","warn","error"]) { const original = console[method].bind(console); console[method] = (...args) => { original(...args); const line=args.map(String).join(" "); if(line.includes("typed-operation")||line.includes("raster export callback=")) void fetch("/__guest_stage",{method:"POST",headers:{"content-type":"text/plain"},body:line.slice(0,2000)}).catch(()=>{}); }; }\n`;
Bun.serve({hostname:"127.0.0.1",port:Number(process.env.RASTER_GUEST_TRACE_PORT ?? 6073),async fetch(request) {
 const url=new URL(request.url);
 if(url.pathname==="/__guest_stage") {if(request.method==="POST"){const line=(await request.text()).slice(0,2000); if(!line.includes("typed-operation slots") || events.at(-1)!==line)events.push(line);if(events.length>128)events.shift();return new Response(null,{status:204});}return Response.json(events);}
 const target=new URL(url.pathname+url.search,"http://127.0.0.1:6060");const forwarded=new Headers(request.headers);forwarded.delete("if-none-match");forwarded.delete("if-modified-since");const response=await fetch(target,{method:request.method,headers:forwarded,redirect:"manual"});const headers=new Headers(response.headers);headers.delete("content-encoding");headers.delete("content-length");
 if(url.pathname==="/"){const body=await response.text();if(!body.includes("<head>"))throw Error("missing HTML head");return new Response(body.replace("<head>","<head><script>localStorage.setItem(\"SEMIO_RUNTIME_DIAGNOSTICS\",\"1\")</script>"),{status:response.status,headers});}
 if(decodeURIComponent(url.pathname).endsWith("/🧵️shard/🟨️shard-worker.js")){const body=await response.text();return new Response(workerHook+body,{status:response.status,headers});}
 return new Response(response.body,{status:response.status,headers});
}});
console.log("Guest stage diagnostics on "+(process.env.RASTER_GUEST_TRACE_PORT ?? "6073"));
