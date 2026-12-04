import schema from "./🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "@semio-tech/schema-validator-ts";

export const OWNED_CAD_SERVE_NONCE_ENV_V1="SEMIO_OWNED_CAD_SERVE_NONCE_V1";
const path="/__semio_owned_cad_serve_v1";
type Activation=Readonly<{variant:string;profile:string;plugins:readonly Readonly<{pluginId:string;artifactSha256:string;sourceContentSha256?:string}>[]}>;
/** 🧾️ Binds a CAD activation receipt to the challenge supplied by the owning serve. */
export function ownedCadServeReceiptPluginV1(nonce:string,renderer:string,activation:Activation){
 const cad=activation.plugins.find(row=>row.pluginId==="cad"),answer={version:1,variant:activation.variant,renderer,profile:activation.profile,pluginId:cad?.pluginId,artifactSha256:cad?.artifactSha256,sourceContentSha256:cad?.sourceContentSha256};
 if(!/^[a-f0-9]{32}$/u.test(nonce)||validateJsonSchemaSubset(schema,answer).length)throw Error("Exact CAD activation and challenge required");
 return {name:"semio-owned-cad-serve-receipt",configureServer(server:{middlewares:{use:(handler:(req:{url?:string;method?:string;headers:Record<string,string|string[]|undefined>},res:{statusCode:number;setHeader:(key:string,value:string)=>void;end:(body?:string)=>void},next:()=>void)=>void)=>void}}){server.middlewares.use((req,res,next)=>{if(req.url!==path)return next();if(req.method!=="GET"||req.headers["x-semio-serve-challenge"]!==nonce){res.statusCode=404;res.end();return;}res.statusCode=200;res.setHeader("content-type","application/json");res.setHeader("cache-control","no-store");res.end(JSON.stringify(answer));});}};
}
/** 🔎 Refuses unrelated listeners and returns the selected child activation identity. */
export async function readOwnedCadServeReceiptV1(base:string,nonce:string){
 if(!/^[a-f0-9]{32}$/u.test(nonce))throw Error("Invalid CAD serve challenge");const response=await fetch(new URL(path,base),{headers:{"x-semio-serve-challenge":nonce},signal:AbortSignal.timeout(3000),redirect:"error"});if(!response.ok)throw Error("CAD serve challenge refused");const answer:unknown=await response.json();if(validateJsonSchemaSubset(schema,answer).length)throw Error("CAD activation receipt refused");return answer as {sourceContentSha256:string;artifactSha256:string};
}
