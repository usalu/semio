/** 🧩 Ticket-only worker dispatch and session correlation; ordinary schemas remain unchanged. */
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
import {createHash} from "node:crypto";
import {plugin} from "bun";
import {labelRetentionOverlayV1} from "./native-private-label-retention";
const base=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards"),ownerPath=resolve(base,"🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts"),workerPath=resolve(base,"🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-worker.ts");
const anchor='    } else if (data.kind === "edit") {';
const branch=`    } else if ((data as any).kind === "held-label-hold" || (data as any).kind === "held-label-recheck" || (data as any).kind === "held-label-apply" || (data as any).kind === "held-label-release") {
      const row=data as any,kind=row.kind,owner=editor.owner as any;
      const fields=kind==="held-label-hold"?["kind","revision","requestId","product","relation","set","property"]:kind==="held-label-apply"?["kind","revision","requestId","token","value"]:["kind","revision","requestId","token"];
      if(editorEdition!=="IFC2X3"||Object.keys(row).sort().join()!==fields.sort().join()||typeof row.requestId!=="string"||!/^[a-zA-Z0-9._-]{1,128}$/.test(row.requestId))throw Error("ifc.label.held-input");
      const control={signal:new AbortController().signal,yieldControl:()=>hostContinuations.yieldContinuation(),progress};
      if(kind==="held-label-hold"){
        const address={product:row.product,relation:row.relation,set:row.set,property:row.property},ids=Object.values(address);
        if(!ids.every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n)||new Set(ids).size!==4||!owner.holdPrivateLabelV1)throw Error("ifc.label.held-input");
        const token=await owner.holdPrivateLabelV1(row.revision,address,control);
        worker.postMessage({kind:"held-label-held",requestId:row.requestId,revision:row.revision,token,...address} as any);
      }else{
        if(typeof row.token!=="string"||!/^[0-9a-f-]{36}$/.test(row.token))throw Error("ifc.label.held-input");
        if(kind==="held-label-recheck"){
          const proof=await owner.recheckHeldPrivateLabelV1(row.revision,row.token,control);
          worker.postMessage({kind:"held-label-checked",requestId:row.requestId,...proof} as any);
        }else if(kind==="held-label-release"){
          owner.releasePrivateLabelV1(row.token);worker.postMessage({kind:"held-label-released",requestId:row.requestId,revision:row.revision} as any);
        }else{
          if(typeof row.value!=="string"||row.value.length>IFC_LABEL_MAX_CODE_UNITS||!row.value.isWellFormed())throw Error("ifc.label.input");
          validateLabelPayload({value:row.value},"IFC2X3");
          const encoded=writeIfcStepValue({kind:"string",value:row.value});if(new TextEncoder().encode(encoded.slice(1,-1)).byteLength>32767)throw Error("ifc.label.exchange-length");
          const applied=await owner.applyHeldPrivateLabelV1(row.revision,row.token,row.value,control);
          editor.record(applied);
          worker.postMessage({kind:"held-label-edited",requestId:row.requestId,change:applied,state:state(editor.owner)} as any);
        }
      }
`;
/** 🔒 Compose only over exact worker and owner source preimages. */
export function labelWorkerOverlayV1(source:string):string {
 if(createHash("sha256").update(source).digest("hex")!=="13932c1389fe0eddceb8c9553f99115d17696e6071699380241ce99a1f42db8d"||source.split(anchor).length!==2)throw Error("ifc.label.worker-overlay");
 return source.replace(anchor,branch+anchor);
}
export function registerLabelWorkerV1(){
 const owner=labelRetentionOverlayV1(readFileSync(ownerPath,"utf8")),worker=labelWorkerOverlayV1(readFileSync(workerPath,"utf8"));
 plugin({name:"held-label-worker-v1",setup(build){for(const [path,contents] of [[ownerPath,owner],[workerPath,worker]])build.onLoad({filter:new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>({contents,loader:"ts",resolveDir:dirname(path)}))}});
}
export {createLabelSessionV1} from "./native-private-label-session-bridge";
