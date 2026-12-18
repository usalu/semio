import{setTimeout as pause}from"node:timers/promises";
import{captureOwnedCommandV1}from"../../../../../🎛️owned-execution/🟦️.ts";
import type{ResourceLeaseControl}from"../../../../../🔒️leases/🟦️.ts";
import{nativeImageHdiutilProgramV1}from"../🛠️hdiutil/🟦️.ts";
import schema from"../../🧬️schema/🔣️.json"with{type:"json"};
const protocol=schema.definitions.ImageProtocol.const;

/** 🏷️ Decodes the system tool's plist primitives without a runtime XML library. */
export function nativeImageInformationV1(xml:string):Record<string,unknown>{
 const tokens=xml.replace(/<\?[\s\S]*?\?>|<!DOCTYPE[^>]*>/gu,"").match(/<[^>]+>|[^<]+/gu)??[];let index=0;
 const peek=():string=>{while(index<tokens.length&&!tokens[index]!.trim())index++;return tokens[index]??"";},take=():string=>{const token=peek();index++;return token;};
 const decode=(value:string)=>value.replace(/&(amp|lt|gt|quot|apos);/gu,(_,key)=>({amp:"&",lt:"<",gt:">",quot:'"',apos:"'"} as Record<string,string>)[key]!);
 const value=():unknown=>{const token=take();if(token==="<true/>")return true;if(token==="<false/>")return false;if(token==="<array/>")return[];if(token==="<dict/>")return{};
  if(token==="<dict>"){const result:Record<string,unknown>=Object.create(null);while(peek()!=="</dict>"){if(take()!=="<key>")throw Error("Invalid image plist key");const key=decode(take());if(take()!=="</key>"||Object.hasOwn(result,key))throw Error("Invalid image plist dictionary");result[key]=value();}take();return result;}
  if(token==="<array>"){const result:unknown[]=[];while(peek()!=="</array>"){if(!peek())throw Error("Incomplete image plist array");result.push(value());}take();return result;}
  const scalar=/^<(string|integer|real|data|date)>$/u.exec(token);if(scalar){const text=peek()===`</${scalar[1]}>`?"":take();if(take()!==`</${scalar[1]}>`)throw Error("Invalid image plist scalar");return scalar[1]==="integer"||scalar[1]==="real"?Number(text):decode(text);}
  throw Error("Unsupported system image plist token");};
 if(!take().startsWith("<plist "))throw Error("System image plist required: "+JSON.stringify(xml.trimStart().slice(0,120)));const result=value();if(take()!=="</plist>"||peek()||!result||typeof result!=="object"||Array.isArray(result))throw Error("Invalid system image plist");return result as Record<string,unknown>;
}


export type NativeImageInventoryPolicyV1=Readonly<{attempts:number;backoffMilliseconds:number;signal?:AbortSignal}>;

/** 🗑️ The one-line notice that current macOS tools print for a deprecated subcommand: a stable, harmless line beside a valid document. */
const deprecationNoise=/^hdiutil: WARNING: '[^']+' is deprecated\. Please use '[^']+' instead\.$/u;
/** 📸️ Accepts only a noise-free system image document: concurrent attach and detach by any process make the tool print `cannot find IO media` beside a valid plist. */
export function nativeImageInventoryV1(text:string):Record<string,unknown>{
 const start=text.indexOf("<?xml"),end=text.lastIndexOf("</plist>");
 if(start<0||end<0)return nativeImageInformationV1(text);
 const noise=(text.slice(0,start)+text.slice(end+8)).split("\n").filter(line=>!deprecationNoise.test(line.trim())).join("\n").trim();
 if(noise)throw Error("Torn system image inventory: "+JSON.stringify(noise.slice(0,160)));
 return nativeImageInformationV1(text.slice(start,end+8));
}

/** 🧯️ The kernel image inventory stayed empty, torn or unreadable through every bounded attempt: a typed refusal that names the attempts and the last fault in both languages, never a crash of the caller. */
export class NativeImageInventoryExhaustedErrorV1 extends Error{
 readonly attempts:number;readonly texts:Readonly<{en:string;de:string}>;
 constructor(failure:Error,attempts:number){
  const en=`${failure.message} (${attempts} consistent inventory attempts exhausted)`,de=`Das Image-Inventar des Systems blieb nach ${attempts} Versuchen leer, unvollständig oder unlesbar: ${failure.message}`;
  super(en+" / "+de,{cause:failure});this.name="NativeImageInventoryExhaustedErrorV1";this.attempts=attempts;this.texts={en,de};
 }
}

/** 🔁️ Re-reads the kernel image inventory until a snapshot is whole and satisfies `accept`: a snapshot taken during concurrent attach or detach may drop images or list one mount point twice, while a lasting violation survives every attempt. */
export async function observeNativeImageInventoryV1<T>(capture:()=>Promise<string>,accept:(information:Record<string,unknown>,text:string)=>T,policy:NativeImageInventoryPolicyV1):Promise<T>{
 let failure:unknown;
 for(let attempt=0;attempt<policy.attempts;attempt++){
  if(attempt)await pause(policy.backoffMilliseconds*attempt+process.pid%7*10,undefined,policy.signal?{signal:policy.signal}:undefined);
  let text:string;
  try{text=await capture();}catch(error){if(!(error instanceof Error&&/ exited with status [0-9]+ signal null/u.test(error.message)))throw error;failure=error;continue;}
  try{return accept(nativeImageInventoryV1(text),text);}catch(error){failure=error;}
 }
 throw failure instanceof Error?new NativeImageInventoryExhaustedErrorV1(failure,policy.attempts):failure;
}

/** 📄️ Captures complete bounded system image metadata before strict structural admission. */
export async function readNativeImageInformationV1(directory:string,control:ResourceLeaseControl):Promise<Record<string,unknown>>{
 return observeNativeImageInventoryV1(()=>captureOwnedCommandV1(nativeImageHdiutilProgramV1,["info","-plist"],directory,{control,output:{maximumBytes:protocol.informationMaximumBytes,maximumLines:protocol.informationMaximumLines}}),information=>information,{attempts:protocol.informationAttempts,backoffMilliseconds:protocol.informationBackoffMilliseconds,signal:control.signal});
}
