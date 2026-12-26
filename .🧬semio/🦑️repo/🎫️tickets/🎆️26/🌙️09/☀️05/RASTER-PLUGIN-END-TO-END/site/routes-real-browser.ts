/** 🌐️ Runs `routes-cases.json` in a real Chromium (debug port 9378) on an address of a running test site: `bun routes-real-browser.ts <this folder>`. */
import {readFileSync} from "node:fs";
const dir=process.argv[2]!;const v=await (await fetch("http://127.0.0.1:9378/json/version")).json();const ws=new WebSocket(v.webSocketDebuggerUrl);await new Promise(r=>ws.onopen=r);
let id=0;const wait=new Map<number,any>();const send=(method:string,params:any={},sessionId?:string)=>new Promise<any>(ok=>{const n=++id;wait.set(n,ok);ws.send(JSON.stringify({id:n,method,params,sessionId}))});ws.onmessage=e=>{const m=JSON.parse(e.data as string);if(m.id){wait.get(m.id)(m.result??m.error)}};
const {targetId}=await send("Target.createTarget",{url:"http://localhost:6195/robots.txt"});const {sessionId:p}=await send("Target.attachToTarget",{targetId,flatten:true});await new Promise(r=>setTimeout(r,1500));
const ev=async(x:string)=>{const r=await send("Runtime.evaluate",{expression:x,awaitPromise:true,returnByValue:true},p);return r.exceptionDetails?JSON.stringify(r.exceptionDetails).slice(0,600):r.result.value};
await ev(readFileSync(dir+"/routes.js","utf8"));
const runner=readFileSync(dir+"/routes-cases.js","utf8").replace("export async function","async function");
const {cases}=JSON.parse(readFileSync(dir+"/routes-cases.json","utf8"));
console.log("cases",cases.length,"for stand-in only",cases.filter((c:any)=>c.standInOnly).length);
console.log(await ev(`(async()=>{${runner}
const count=async q=>{const d=await new Promise((o,n)=>{const r=indexedDB.open("semio-static-store");r.onsuccess=()=>o(r.result);r.onerror=n});const k=await new Promise(o=>{d.transaction(["documents"]).objectStore("documents").getAllKeys().onsuccess=e=>o(e.target.result)});d.close();return k.filter(x=>x.startsWith(q.get("uri")+"\\n"+q.get("documentId")+"\\n")).length};
return JSON.stringify(await runRouteCases(${JSON.stringify(cases)},{fetch:(...a)=>globalThis.fetch(...a),count}),null,1)})()`));process.exit(0);
