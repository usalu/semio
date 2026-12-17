import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🔣️children.json" with {type:"json"};

type HeldBuildChildRequestV1=Readonly<{version:1;kind:"build-child";nonce:string;id:number;argv:readonly string[]}>;

/** 🎟️ Narrows each finite wire request to one unused vector already approved by its issuer. */
export function createHeldBuildChildRequestsV1(nonce:string,approved:readonly (readonly string[])[]):(value:unknown)=>HeldBuildChildRequestV1{
 if(!/^[a-f0-9]{32}$/u.test(nonce)||!approved.length||approved.length>16)throw Error("Bounded issuer-approved child selections required");
 const allowed=new Set(approved.map(args=>JSON.stringify(args))),ids=new Set<number>(),used=new Set<string>();if(allowed.size!==approved.length)throw Error("Unique issuer-approved child selections required");
 return value=>{if(validateJsonSchemaSubset(schema,value).length)throw Error("Closed held build child request required");const frame=value as HeldBuildChildRequestV1,key=JSON.stringify(frame.argv);if(frame.nonce!==nonce||!allowed.has(key)||used.has(key)||ids.has(frame.id))throw Error("Unused issuer-approved child selection required");used.add(key);ids.add(frame.id);return Object.freeze({...frame,argv:Object.freeze([...frame.argv])});};
}
