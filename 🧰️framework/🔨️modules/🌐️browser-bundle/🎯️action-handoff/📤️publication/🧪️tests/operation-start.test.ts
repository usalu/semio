import {expect, test} from "bun:test";
import Ajv from "ajv";
import {encodePackValue} from "../../../../🎁️packs/🟦️.ts";
import {encodeAppFrame} from "../../../../🧾️app-channel/🎞️frame-codec/🟦️.ts";
import {parseBrowserActorOperationStartV1} from "../../🟦️.ts";
import {decodeBrowserActorCommandPublicationV1, decodeBrowserActorIntentPublicationV1} from "../🟦️.ts";
import schema from "../🧬️operation-start.schema.json" with {type:"json"};
import cases from "./🔣️operation-start.json" with {type:"json"};

test("operation start has a closed bounded schema",()=>{
 const oracle=new Ajv({strict:false}).compile(schema);
 for(const row of cases){expect(oracle(row.value)).toBe(row.valid);if(row.valid)expect(parseBrowserActorOperationStartV1(row.value)).toEqual(row.value);else expect(()=>parseBrowserActorOperationStartV1(row.value)).toThrow();}
 expect(()=>parseBrowserActorOperationStartV1({operationId:"18446744073709551616",generation:"1"})).toThrow();
});

test("only the matching command owns its issued operation receipt",()=>{
 const make=(seq:number,output:unknown,invocationId:string)=>encodeAppFrame({Invocation:{in_reply_to:seq,output:encodePackValue(output),diagnostics:new Uint8Array(),ui_scope:new Uint8Array(),history_patch:new Uint8Array(),messages:new Uint8Array(),mutations:encodePackValue([]),inverse_group:encodePackValue({invocationId,mutations:[],inverseMutations:[]})}});
 const exact=make(9,{operationId:"7",generation:"2"},"operation:7:2");
 expect(decodeBrowserActorCommandPublicationV1(exact,9)).toMatchObject({kind:"invocation",started:{operationId:"7",generation:"2"}});
 expect(()=>decodeBrowserActorCommandPublicationV1(exact,10)).toThrow();
 expect(()=>decodeBrowserActorCommandPublicationV1(make(9,{operationId:"7",generation:"2"},"operation:8:2"),9)).toThrow();
 expect(()=>decodeBrowserActorCommandPublicationV1(make(9,{operationId:"7"},"operation:7:2"),9)).toThrow();
 expect(decodeBrowserActorCommandPublicationV1(make(9,{operationId:"7",generation:"2"},"export:0"),9)).not.toHaveProperty("started");
 expect(()=>decodeBrowserActorCommandPublicationV1(make(9,null,"operation:7:2"),9)).toThrow();
});

test("an invocation and a typed completion are distinct actor publications",()=>{
 const invocation=encodeAppFrame({Invocation:{in_reply_to:9,output:encodePackValue(null),diagnostics:new Uint8Array(),ui_scope:new Uint8Array(),history_patch:new Uint8Array(),messages:new Uint8Array(),mutations:encodePackValue([]),inverse_group:encodePackValue({invocationId:"selection",mutations:[],inverseMutations:[]})}});
 const completion=encodeAppFrame({OperationCompleted:{operation:7n,revision:9n,ui_scope:new Uint8Array(),history_patch:new Uint8Array()}});
 const decoded=decodeBrowserActorCommandPublicationV1(invocation,9);
 expect(decoded.kind).toBe("invocation");
 expect("started" in decoded).toBe(false);
 expect(decodeBrowserActorCommandPublicationV1(completion,9)).toMatchObject({kind:"operation-completed",operation:7n,revision:9n});
});

test("a mounted UI intent can only accept an addressed native operation start",()=>{
 const make=(seq:number,invocationId:string)=>encodeAppFrame({Invocation:{in_reply_to:seq,output:encodePackValue({operationId:"7",generation:"2"}),diagnostics:new Uint8Array(),ui_scope:new Uint8Array(),history_patch:new Uint8Array(),messages:new Uint8Array(),mutations:encodePackValue([]),inverse_group:encodePackValue({invocationId,mutations:[],inverseMutations:[]})}});
 const addressed=make(9,"operation:7:2");
 expect(decodeBrowserActorIntentPublicationV1(addressed,9)).toMatchObject({kind:"invocation",started:{operationId:"7",generation:"2"}});
 expect(()=>decodeBrowserActorIntentPublicationV1(addressed,10)).toThrow();
 expect(()=>decodeBrowserActorIntentPublicationV1(addressed)).toThrow();
 expect(()=>decodeBrowserActorIntentPublicationV1(make(9,"business:0"),9)).toThrow();
 expect(decodeBrowserActorIntentPublicationV1(make(0,"business:0"),9).kind).toBe("completion");
});
