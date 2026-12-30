/** 🔌️ Does one REAL plug keep a connection open? Asks a single device only what it tells anybody without a password: who it is, and the refusal (401) of its status, as our normal reading does first. No password is read, no switching call exists in this file. usage: bun plug-keeps-connection.ts */
import http from "node:http";
import {readFileSync} from "node:fs";
const device=JSON.parse(readFileSync("/Users/Shared/semio-store/v1/fleet/power/inventory.json","utf8")).outlets[0] as {host:string;id:string},agent=new http.Agent({keepAlive:true,maxSockets:1,maxFreeSockets:1,timeout:45000}),ports=new Set<number>();
const ask=(method:"Shelly.GetDeviceInfo"|"Shelly.GetStatus")=>new Promise<string>((resolve,reject)=>{
 const body=JSON.stringify({id:7,method}),at=performance.now(),request=http.request({hostname:device.host,port:80,path:"/rpc",method:"POST",agent,headers:{"Content-Type":"application/json","Content-Length":Buffer.byteLength(body)},signal:AbortSignal.timeout(2500)},response=>{
  const port=response.socket?.localPort;if(port!==undefined)ports.add(port);let text="";response.on("data",part=>{text+=part;});response.on("error",reject);
  response.on("end",()=>{const known=response.statusCode===200&&JSON.parse(text).result?.id===device.id;resolve(`${method} status ${response.statusCode}${known?", the right device":""}, connection header: ${response.headers.connection??"none"}, local port ${port??"unknown"}, ${Math.round(performance.now()-at)} ms`);});
 });
 request.on("error",reject);request.end(body);
});
for(const pause of [0,16000]){if(pause)await new Promise(done=>setTimeout(done,pause));for(const method of ["Shelly.GetDeviceInfo","Shelly.GetStatus","Shelly.GetDeviceInfo"] as const)console.log(await ask(method).catch(error=>`${method} failed: ${(error as Error).message}`));}
console.log("different local ports:",ports.size);
const seen=Bun.spawnSync(["/usr/sbin/netstat","-anp","tcp"]).stdout.toString().split("\n").filter(line=>line.includes(device.host+".80 "));console.log("connections to this plug on this machine now, all programs:",seen.length,[...new Set(seen.map(line=>line.trim().split(/\s+/u).at(-1)))].join(" "));
process.exit(0);
