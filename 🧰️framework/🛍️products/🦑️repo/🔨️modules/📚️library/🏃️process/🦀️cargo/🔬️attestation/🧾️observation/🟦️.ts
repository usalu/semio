import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import { refuseLibraryProcessV1 } from "../../../📖️texts/🟦️.ts";

/** 🧾️ Collects one Cargo invocation JSON stream without mixing diagnostics or attempts. */
export function createCargoInvocationObservationV1(){
 const limits=schema.definitions.Limits.const,units:{message:Record<string,unknown>;evidence:Readonly<{version:1;kind:"discovery";paths:readonly string[];producer:null}>}[]=[],buildScripts:Record<string,unknown>[]=[];
 let bytes=0,finished=0,success=false,invalid=false,closed=false;
 return {
  line(line:string,stream:"stdout"|"stderr"){
   if(closed)throw refuseLibraryProcessV1("failed","cargo.cargo-invocation-observation-closed");
   if(stream!=="stdout")return;
   const size=Buffer.byteLength(line);if(size>limits.maximumLineBytes){invalid=true;return;}
   if(!line.startsWith("{"))return;
   let value:unknown;try{value=JSON.parse(line);}catch{invalid=true;return;}
   if(typeof value!=="object"||value===null||Array.isArray(value))return;
   const message=value as Record<string,unknown>,reason=message.reason;
   if(reason!=="compiler-artifact"&&reason!=="build-script-executed"&&reason!=="build-finished")return;
   bytes+=size;if(bytes>limits.maximumMessageBytes||units.length+buildScripts.length+finished>=limits.maximumMessages){invalid=true;return;}
   if(finished>0&&reason!=="build-finished")invalid=true;
   if(reason==="compiler-artifact")units.push({message,evidence:{version:1,kind:"discovery",paths:[],producer:null}});
   else if(reason==="build-script-executed")buildScripts.push(message);
   else{finished++;if(typeof message.success!=="boolean")invalid=true;success=message.success===true;}
  },
  finish(status:number){
   if(closed)throw refuseLibraryProcessV1("failed","cargo.cargo-invocation-observation-closed");closed=true;
   if(invalid||status!==0||units.length===0||finished!==1||!success)throw refuseLibraryProcessV1("invalid","cargo.complete-successful-cargo-invocation-observation-require");
   return Object.freeze({units:Object.freeze(units),buildScripts:Object.freeze(buildScripts)});
  }
 };
}

/** 📮️ Publishes and consumes only the receipt of one complete successful observation. */
export async function publishCargoInvocationObservationV1(observer:ReturnType<typeof createCargoInvocationObservationV1>,status:number,write:(rows:ReturnType<typeof observer.finish>)=>Promise<string>,consume:(path:string)=>Promise<void>):Promise<void>{
 const rows=observer.finish(status),path=await write(rows);await consume(path);
}
