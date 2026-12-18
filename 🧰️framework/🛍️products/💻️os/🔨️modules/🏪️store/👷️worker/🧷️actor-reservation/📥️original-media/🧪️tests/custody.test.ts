import { expect,test } from "bun:test";
import Ajv from "ajv";
import {encodeBackboneWorkerRequest,decodeBackboneWorkerRequest,encodeBackboneWorkerResponse,decodeBackboneWorkerResponse} from "@semio-tech/framework/backbone";
import schema from "../../../../../🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json" with {type:"json"};
import {parseBrowserActorActionRequestV1,parseBrowserActorActionResultV1} from "@semio-tech/framework/browser-bundle/action-handoff";
import loan from "../🧬️schema/🧫️fixture.json" with {type:"json"};
import { PickerActionRegistry } from "../action-owner.ts";
import { SignedOriginalMediaOwner } from "../🟦️.ts";
import { registerPickerCustody } from "../custody.ts";

function fixture(){
 const child={},foreign={};let active={child:child as object|null,activationGeneration:12n,closed:false};const registry=new PickerActionRegistry(()=>active,(candidate,action)=>candidate===child&&action.appId==="a"&&action.windowKindId==="w"&&action.actionId==="open");
 registry.issue(child,{activationGeneration:12n,sequence:4,instanceId:loan.loan.instanceId,documentId:loan.loan.documentId,surfaceId:"surface",appId:"a",windowKindId:"w",windowId:"w-1",actionId:"open"});
 const owner=new SignedOriginalMediaOwner(loan.loan.documentId,()=>({child:active.child,bindingGeneration:1n,closed:active.closed}));
 const sent:string[]=[];let returnedSequence=4n;let swap=false;
 const step=async(event:any,observe:(v:unknown)=>void)=>{if(!event)return;sent.push(event.val.control.tag);if(swap)active={...active,child:foreign};const phase=event.val.control.tag;observe({kind:0,originalMediaAck:{loan:loan.loan,owner:BigInt(loan.loan.instanceId),seq:9n,kind:loan.kind,extent:0,phase,result:"accepted",pageIndex:null,commit:null,custody:phase==="custody-page"?{activationGeneration:12n,actionSequence:returnedSequence}:null}})};
 return {child,foreign,registry,owner,sent,step,setForeignSequence:()=>{returnedSequence=5n},replaceChild:()=>{swap=true}};
}

test("exact native Picker page and ACK bind the issued action to the media owner",async()=>{const f=fixture();await registerPickerCustody(loan,loan.loan.documentId,f.child,9n,f.registry,f.owner,f.step);expect(f.sent).toEqual(["custody-page","custody-ack"]);expect(f.owner.verify(loan).actionSequence).toBe(4);expect(f.registry.lookup(f.child,12n,4n)).toBeNull()});
test("foreign action and replaced child cannot register a Picker",async()=>{for(const configure of [(f:ReturnType<typeof fixture>)=>f.setForeignSequence(),(f:ReturnType<typeof fixture>)=>f.replaceChild()]){const f=fixture();configure(f);await expect(registerPickerCustody(loan,loan.loan.documentId,f.child,9n,f.registry,f.owner,f.step)).rejects.toThrow("picker-custody.foreign-action");expect(f.sent).toEqual(["custody-page"]);expect(()=>f.owner.verify(loan)).toThrow("signed-original-media.stale-owner")}});

test("signed media request and receipt use the authored action schema",()=>{
 const owner={scope:{spaceId:"s",documentId:loan.loan.documentId},verifiedSurfaceId:"surface",appChannelVersion:25,activationGeneration:"12",instanceId:0,surfaceRevision:1,actionSequence:9};
 const input={kind:"browser-actor-action",...owner,payload:{kind:"original-media",issued:loan,frame:{phase:"cancel"}}};
 const ajv=new Ajv({strict:true});ajv.addSchema(schema);expect(ajv.getSchema(schema.$id+"#/definitions/request")!(input)).toBe(true);expect(parseBrowserActorActionRequestV1(input).payload.kind).toBe("original-media");
 const output={kind:"browser-actor-action-result",...owner,outcome:"guest-applied",mutationCount:0,commit:null,hostEffects:[],historyPatches:[],originalMediaReceipt:{operationId:loan.loan.operationId,phase:"cancel",result:"accepted"}};
 expect(ajv.getSchema(schema.$id+"#/definitions/result")!(output)).toBe(true);expect(parseBrowserActorActionResultV1(output).originalMediaReceipt).toEqual(output.originalMediaReceipt);
 const clientInstanceId="2ed849c7-6e0c-44be-9acf-3b2dc555bbfa";expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest({...input,clientInstanceId})).kind).toBe("browser-actor-action");expect(decodeBackboneWorkerResponse(encodeBackboneWorkerResponse({...output,clientInstanceId})).kind).toBe("browser-actor-action-result");
});
