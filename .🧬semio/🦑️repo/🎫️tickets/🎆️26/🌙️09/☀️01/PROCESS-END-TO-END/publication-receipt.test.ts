import {test,expect} from "bun:test";
import Ajv from "ajv";
import cases from "./publication-receipt-cases.json";
import {parseBrowserActorPublicationReceiptV1} from "../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts";
import {encodeBackboneWorkerRequest,decodeBackboneWorkerRequest} from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts";
test("publication receipt exact owner and worker wire",()=>{
 const schema={type:"object",additionalProperties:false,required:Object.keys(cases.valid),properties:{kind:{const:cases.valid.kind},scope:{type:"object",additionalProperties:false,required:["spaceId","documentId"],properties:{spaceId:{type:"string",minLength:1},documentId:{type:"string",minLength:1}}},verifiedSurfaceId:{type:"string",minLength:1},appChannelVersion:{const:28},activationGeneration:{type:"string",pattern:"^[1-9][0-9]{0,19}$"},instanceId:{type:"integer",minimum:0,maximum:4294967295},surfaceRevision:{type:"integer",minimum:1},actionSequence:{type:"integer",minimum:1},status:{enum:["applied","unavailable"]}}};
 const admit=new Ajv().compile(schema);expect(admit(cases.valid)).toBe(true);expect(parseBrowserActorPublicationReceiptV1(cases.valid)).toEqual(cases.valid);
 for(const mutation of cases.invalid){const row={...cases.valid,...mutation};expect(admit(row)).toBe(false);expect(()=>parseBrowserActorPublicationReceiptV1(row)).toThrow();}
 const request={...cases.valid,clientInstanceId:"12345678-1234-4123-8123-123456789abc"} as any;expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(request))).toEqual(request);
});
