import type {IncomingMessage,ServerResponse} from "node:http";
import {once} from "node:events";
import {realpathSync} from "node:fs";
import {isAbsolute,relative,resolve,sep} from "node:path";
import {readViteRuntimeChannelsV1,type ViteRuntimeChannelV1} from "@semio-tech/repo-lib/dev";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.definitions.Protocol.const,files=schema.properties.file.enum;
type LazyFileV1=(typeof files)[number];

/** 🧭️ Selects only the two exact browser module requests. */
export function lazyEngineRequestV1(url:string|undefined):LazyFileV1|undefined{
 if(typeof url!=="string")return undefined;
 return files.find(file=>url===protocol.route+"/"+file);
}

/** 🕸️ Proxies only the selected browser engine through the parent-owned authenticated channel. */
export function lazyEngineVitePluginV1(channel:ViteRuntimeChannelV1,deliveryRoot:string,request:typeof fetch=fetch){
 const [owned]=readViteRuntimeChannelsV1([channel]);if(!owned||owned.name!==protocol.channel)throw Error("Exact lazy engine channel required");
 if(!isAbsolute(deliveryRoot)||resolve(deliveryRoot)!==deliveryRoot)throw Error("Canonical lazy engine root required");
 let physical=deliveryRoot;try{physical=realpathSync(deliveryRoot);}catch{}
 const deny=[...new Set([deliveryRoot,physical])].map(path=>path.split(sep).join("/").replace(/[\\*?\[\]{}()!+@]/gu,"\\$&")+"/**");
 let serverRoot="",publicRoot:string|false=false;
 return {name:"semio-lazy-puzzle-engine",enforce:"pre" as const,
  config(){return {server:{fs:{deny:[".env",".env.*","*.{crt,pem}","**/.git/**",...deny]}}};},
  configResolved(value:unknown){const config=value as {root:string;publicDir:string|false;server:{fs:{strict:boolean}}};if(!config.server.fs.strict)throw Error("Strict Vite filesystem policy required for lazy engine");serverRoot=config.root;publicRoot=config.publicDir;},
  resolveId(id:string){if(id==="@semio-tech/puzzle-wasm"||id==="@semio-tech/puzzle-wasm/semio_puzzle.js")return {id:protocol.route+"/semio_puzzle.js",external:true as const};if(id==="@semio-tech/puzzle-wasm/semio_puzzle_bg.wasm")return {id:protocol.route+"/semio_puzzle_bg.wasm",external:true as const};if(id.startsWith("@semio-tech/puzzle-wasm/")||id.startsWith("@semio-tech/puzzle-wasm?"))throw Error("Undeclared lazy engine module");},
  configureServer(server:{middlewares:{use:(handler:(req:IncomingMessage,res:ServerResponse,next:()=>void)=>void)=>void}}){
   server.middlewares.use((req,res,next)=>{
    if(!req.url?.startsWith(protocol.route+"/")){
     try{const pathname=decodeURIComponent(new URL(req.url??"/","http://127.0.0.1").pathname),fsPath=pathname.slice(4),paths=pathname.startsWith("/@fs/")?[process.platform==="win32"&&/^\/[A-Za-z]:\//u.test(fsPath)?fsPath.slice(1):fsPath]:[resolve(serverRoot,"."+pathname),...publicRoot?[resolve(publicRoot,"."+pathname)]:[]],root=realpathSync(deliveryRoot);for(const path of paths){let actual:string;try{actual=realpathSync(path);}catch{continue;}const tail=relative(root,actual);if(tail===""||tail!==".."&&!tail.startsWith(".."+sep)&&!isAbsolute(tail)){res.statusCode=403;res.end();return;}}}catch{}
     return next();
    }
    const file=lazyEngineRequestV1(req.url);if(req.method!=="GET"||file===undefined){res.statusCode=404;res.end();return;}
    const controller=new AbortController(),close=()=>{if(!res.writableEnded)controller.abort();};res.once("close",close);
    void (async()=>{
     const response=await request(owned.endpoint,{method:"POST",headers:{"content-type":"application/json",[protocol.header]:owned.secret},body:JSON.stringify({version:1,file}),signal:controller.signal,redirect:"error"});
     const length=response.headers.get("content-length"),size=length!==null&&/^(0|[1-9][0-9]*)$/u.test(length)?Number(length):NaN;
     if(!response.ok||!response.body||!Number.isSafeInteger(size)||size>protocol.maximumBytes)throw Error("Lazy engine publication unavailable");
     res.statusCode=200;res.setHeader("content-type",file.endsWith(".wasm")?"application/wasm":"text/javascript; charset=utf-8");res.setHeader("content-length",String(size));res.setHeader("cache-control","no-store");
     const reader=response.body.getReader();let total=0;
     try{for(;;){const {done,value}=await reader.read();if(done)break;total+=value.byteLength;if(total>size)throw Error("Lazy engine response exceeded its bound");if(!res.write(value))await once(res,"drain",{signal:controller.signal});}if(total!==size)throw Error("Lazy engine response shortened");res.end();}finally{reader.releaseLock();}
    })().catch(()=>{if(!res.headersSent){res.statusCode=503;res.end();}else res.destroy();}).finally(()=>res.off("close",close));
   });
  }
 };
}
