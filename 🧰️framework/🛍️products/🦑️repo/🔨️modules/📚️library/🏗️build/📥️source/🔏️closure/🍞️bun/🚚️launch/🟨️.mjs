import {createHash} from "node:crypto";
import {deflateRawSync} from "node:zlib";
import closure from "../../🧬️schema/🔣️.json" with {type:"json"};
import sealed from "../../../../🏛️sealed/🔣️.json" with {type:"json"};

const maximumBytes=closure.definitions.Policy.const.maximumLoaderBytes;

/** 🚚️ Transports the exact immutable loader through a bounded, authenticated eval bootstrap. */
export function capturedLoaderArgumentsV1(loader,args){
 const bytes=Buffer.from(loader,"utf8");
 if(!bytes.length||bytes.length>maximumBytes||bytes.toString("utf8")!==loader)throw Error("Bounded UTF-8 captured loader required");
 const digest=createHash("sha256").update(bytes).digest("hex"),packed=deflateRawSync(bytes).toString("base64");
 const bootstrap=`const{inflateRawSync}=await import('node:zlib'),{createHash}=await import('node:crypto');
const bytes=inflateRawSync(Buffer.from('${packed}','base64'),{maxOutputLength:${maximumBytes}});
if(createHash('sha256').update(bytes).digest('hex')!=='${digest}')throw Error('Captured loader digest changed');
const source=new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(bytes),osArguments=process.execArgv,at=osArguments.indexOf('--eval');
if(at<0||at+1===osArguments.length||osArguments.lastIndexOf('--eval')!==at)throw Error('Actual single captured loader transport required');
const evaluated=Object.freeze(osArguments.map((value,index)=>index===at+1?source:value));
const scope=new Proxy(process,{get:(target,key)=>key==='execArgv'?evaluated:Reflect.get(target,key,target)});
await Object.getPrototypeOf(async()=>{}).constructor('process','require',source)(scope,require);`;
 return ["--eval",bootstrap,"--",...args];
}

/** 📏️ Bounds the quoted CreateProcess command line conservatively using UTF-16 code units. */
export function capturedCommandLineFitsV1(command,args,maximum=sealed.maximumCommandLineCharacters){
 const quotedLength=value=>value.replace(/(\\*)"/gu,'$1$1\\"').replace(/(\\+)$/u,'$1$1').length+2;
 return [command,...args].reduce((length,value)=>length+quotedLength(value)+1,0)<=maximum;
}
