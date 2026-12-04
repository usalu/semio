const events: unknown[] = [];
const upstream = "http://127.0.0.1:6160";
const inject = `import { decodePackValue as diagnosticDecodePack } from "/@fs/Users/ueli/Documents/semio/🧰️framework/📦️packages/🟦️typescript/🎁️packs/🟦️.ts";\n`;
Bun.serve({hostname:"127.0.0.1",port:6165,async fetch(request) {
 const url = new URL(request.url);
 if(url.pathname === "/__wgpu_fault") {
  if(request.method === "POST") { events.push(await request.json());return new Response(null,{status:204}); }
  return Response.json(events);
 }
 if(url.pathname === "/__wgpu_trace") {
  if(request.method === "POST") { events.push(await request.json()); if(events.length>128)events.shift();return new Response(null,{status:204}); }
  return Response.json(events);
 }
 const target = new URL(url.pathname + url.search,upstream);
 const forwarded = new Headers(request.headers); forwarded.delete("if-none-match");forwarded.delete("if-modified-since");
 const response=await fetch(target,{method:request.method,headers:forwarded,redirect:"manual"});
 const headers=new Headers(response.headers);headers.delete("content-encoding");headers.delete("content-length");
 if(url.pathname === "/" && (headers.get("content-type")??"").includes("text/html")) {
  const html=await response.text();
  const observer=`<script>try{localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS","1")}catch{};(()=>{let busy=false,last="";setInterval(async()=>{if(busy)return;const api=window.semioWgpuIntrospection;if(!api)return;busy=true;try{const chrome=JSON.parse(await api.dumpChrome()),structure=JSON.parse(await api.dumpStructure());const rows=(chrome.actions??[]).map(a=>({seq:a.seq,controllerId:a.controllerId,action:a.action,origin:a.origin,windowId:a.windowId,args:a.args&&Object.fromEntries(Object.entries(a.args).filter(([k])=>["surfaceId","layerId","tool","phase","domainId","merge","method"].includes(k)))}));const hits=(chrome.hits??[]).filter(h=>/paint|brush|action|utility|raster/i.test(String(h.controlId??""))).map(h=>({controlId:h.controlId,kind:h.kind,rect:h.rect,windowId:h.windowId}));const nodes=(structure.nodes??[]).filter(n=>/scene|paint/i.test(String(n.kind))).map(n=>({path:n.path,kind:n.kind,rect:n.rect,visible:n.visible}));const value={generation:chrome.generation,armed:chrome.armed,actions:rows,hits,nodes,windowId:structure.windowId,windowIds:structure.windowIds};const wire=JSON.stringify(value);if(wire!==last){last=wire;await fetch("/__wgpu_trace",{method:"POST",headers:{"content-type":"application/json"},body:wire})}}catch(e){await fetch("/__wgpu_trace",{method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify({error:String(e).slice(0,200)})}).catch(()=>{})}finally{busy=false}},2000)})();</script>`;
  return new Response(html.replace("</head>",observer+"</head>"),{status:response.status,headers});
 }
 if(!decodeURIComponent(url.pathname).endsWith("/🚀️boot.js/🟨️.js")) return new Response(response.body,{status:response.status,headers});
 let body=await response.text();
 const anchor="this.fault = { code, detail, originalFailure };";
 const compact="this.fault = { code, detail,originalFailure };";
 const actual=body.includes(anchor)?anchor:compact;
 if(!body.includes(actual)) throw Error("Missing fault custody anchor");
 body=body.replace(actual, `if (originalFailure) { try { const decoded = decodePackValue(originalFailure.bytes); void fetch("/__wgpu_fault", {method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify({code,decoded},(_,v)=>typeof v === "bigint" ? v.toString() : v)}); } catch (error) { void fetch("/__wgpu_fault",{method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify({code,decodeError:String(error)})}); } } ${actual}`);
 return new Response(body,{status:response.status,headers});
}});
console.log("WGPU diagnostic proxy: http://127.0.0.1:6165; evidence /__wgpu_fault");
