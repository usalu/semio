import { expect,test } from "bun:test";
import Ajv from "ajv";
import cancellation from "./ui-cancel.json";
import cancellationSchema from "./ui-cancel.schema.json";
import { inspectOpenedSharedCheckpointV1 } from "./ui.ts";
import type { OpenedUiV1 } from "../🟦️.ts";
const evidence={spaceId:"s",documentId:"d",checkpointId:"a".repeat(64),descriptorDigestV1:"b".repeat(64),head:7,aggregateSha256:"c".repeat(64)};
function actor(instance:string,options:{foreign?:boolean;diverged?:boolean;retire?:boolean}={}) {
 let calls=0;
 return {
  async click(){},
  async observe(selector:string){
   if(selector==="[data-surface-role]"){calls++;return [{visible:true,text:"",attributes:{"data-surface-role":"editor","data-surface-space-id":options.foreign?"other":"s","data-surface-document-id":"d","data-surface-session-instance-id":options.retire&&calls>1?"replaced":instance,"data-surface-window-id":"window"}}];}
   if(selector==="[data-semio-shared-checkpoint]")return [{visible:true,text:"",attributes:{"data-checkpoint-phase":"verified"}}];
   const field=selector.match(/data-checkpoint-field="([^"]+)"/)?.[1] as keyof typeof evidence;
   return [{visible:true,text:String(field==="head"&&options.diverged?8:evidence[field]),attributes:{}}];
  }
 } as unknown as OpenedUiV1;
}
test("opened UI checkpoint compares distinct fenced editors",async()=>{
 const signal=new AbortController().signal;
 const context={spaceId:"s",documentId:"d",locale:"en" as const,signal,a:actor("a"),b:actor("b")};
 expect((await inspectOpenedSharedCheckpointV1(context))[0]?.status).toBe("passed");
 for(const bad of [{a:actor("same"),b:actor("same")},{a:actor("a",{foreign:true}),b:actor("b")},{a:actor("a"),b:actor("b",{diverged:true})},{a:actor("a",{retire:true}),b:actor("b")}])
  await expect(inspectOpenedSharedCheckpointV1({...context,...bad})).rejects.toThrow();
});


test("failed checkpoint verification stops its still-pending sibling",async()=>{
 expect(new Ajv().compile(cancellationSchema)(cancellation)).toBe(true);
 const started=Promise.withResolvers<void>(),release=Promise.withResolvers<void>(),clicks:string[]=[];
 const a={...actor("a"),async click(selector:string){if(selector==="[data-semio-checkpoint-verify]"){await started.promise;throw Error("verification refused");}}} as OpenedUiV1;
 const b={...actor("b"),async click(selector:string){clicks.push(selector.includes("s-sync-status")?"s-sync-status":"verify");if(clicks.length===1){started.resolve();await release.promise;}}} as OpenedUiV1;
 const context={spaceId:"s",documentId:"d",locale:"en" as const,signal:new AbortController().signal,a,b};
 const pending=inspectOpenedSharedCheckpointV1(context);
 await expect(pending).rejects.toThrow("verification refused");release.resolve();
 for(let turn=0;turn<4;turn++)await Promise.resolve();
 expect(clicks).toEqual(cancellation.permittedClicks);
});
