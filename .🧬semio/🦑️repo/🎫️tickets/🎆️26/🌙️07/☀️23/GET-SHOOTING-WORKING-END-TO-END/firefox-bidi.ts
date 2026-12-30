import {spawn,type ChildProcess} from "node:child_process";
import {mkdtemp,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";

export function parseBidiEndpointV1(log:string):string|null {
 const match=/^WebDriver BiDi listening on ws:\/\/127\.0\.0\.1:(\d+)$/m.exec(log);
 if(!match)return null;
 const port=Number(match[1]);
 return Number.isInteger(port)&&port>=1&&port<=65535?"ws://127.0.0.1:"+port+"/session":null;
}
export function firefoxProfilePreferencesV1():string {return 'user_pref("intl.accept_languages", "en-US,en");\nuser_pref("intl.locale.requested", "en-US");\n'}
type Pending={resolve:(value:any)=>void;reject:(error:Error)=>void;timer:ReturnType<typeof setTimeout>};
export type FirefoxBidiV1={command:(method:string,params:unknown)=>Promise<any>;events:{method:string;params:any}[]};
async function stopChild(child:ChildProcess):Promise<void>{
 if(child.exitCode!==null||child.signalCode!==null)return;
 child.kill("SIGTERM");
 await new Promise<void>(resolve=>{
  const timer=setTimeout(()=>{if(child.exitCode===null&&child.signalCode===null)child.kill("SIGKILL");resolve()},3000);
  child.once("exit",()=>{clearTimeout(timer);resolve()});
 });
}
export async function withStockFirefoxBidiV1<T>(body:(browser:FirefoxBidiV1)=>Promise<T>):Promise<T>{
 const profile=await mkdtemp(join(import.meta.dir,"🗑️generated","firefox-bidi-"));
 await writeFile(join(profile,"user.js"),firefoxProfilePreferencesV1(),{flag:"wx"});
 const displayMode=process.env.SEMIO_FIREFOX_HEADED==="1"?[]:["--headless"];
 const child=spawn("/Applications/Firefox.app/Contents/MacOS/firefox",[...displayMode,"--no-remote","--profile",profile,"--remote-debugging-port","0"],{stdio:["ignore","pipe","pipe"]});
 let log="",socket:WebSocket|undefined,next=0;
 child.stdout!.on("data",data=>{log+=String(data)});
 child.stderr!.on("data",data=>{log+=String(data)});
 try{
  const deadline=Date.now()+15000;
  while(!parseBidiEndpointV1(log)&&child.exitCode===null&&child.signalCode===null&&Date.now()<deadline)await new Promise(r=>setTimeout(r,100));
  const endpoint=parseBidiEndpointV1(log);
  if(!endpoint)throw Error("Firefox BiDi listener did not start: "+log);
  socket=new WebSocket(endpoint);
  await new Promise<void>((resolve,reject)=>{
   const timer=setTimeout(()=>reject(Error("BiDi connection timed out")),5000);
   socket!.onopen=()=>{clearTimeout(timer);resolve()};
   socket!.onerror=()=>{clearTimeout(timer);reject(Error("BiDi connection failed"))};
  });
  const pending=new Map<number,Pending>(),events:{method:string;params:any}[]=[];
  socket.onmessage=event=>{
   const message=JSON.parse(String(event.data));
   if(typeof message.method==="string"){events.push({method:message.method,params:message.params});return}
   const row=pending.get(message.id);if(!row)return;
   pending.delete(message.id);clearTimeout(row.timer);
   if(message.type==="error")row.reject(Error(JSON.stringify(message)));else row.resolve(message.result);
  };
  socket.onclose=()=>{for(const row of pending.values()){clearTimeout(row.timer);row.reject(Error("BiDi connection closed"))}pending.clear()};
  const command=(method:string,params:unknown)=>new Promise<any>((resolve,reject)=>{
   const id=++next,timer=setTimeout(()=>{pending.delete(id);reject(Error(method+" timed out"))},15000);
   pending.set(id,{resolve,reject,timer});socket!.send(JSON.stringify({id,method,params}));
  });
  await command("session.new",{capabilities:{alwaysMatch:{}}});
  try{return await body({command,events})}finally{await command("session.end",{}).catch(()=>{})}
 }finally{
  socket?.close();await stopChild(child);await rm(profile,{recursive:true,force:true});
 }
}
