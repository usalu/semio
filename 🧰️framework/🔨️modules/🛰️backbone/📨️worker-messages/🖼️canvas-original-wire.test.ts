import {expect,it} from "vitest";
import Ajv from "ajv";
import schema from "./🖼️canvas-original.schema.json";
import {encodeBackboneWorkerRequest,decodeBackboneWorkerRequest,encodeBackboneWorkerResponse,decodeBackboneWorkerResponse} from "../🧱️worker-wire/🟦️.ts";

it("round trips the admitted canvas owner and actual progress over worker wire",()=>{
 const owner={documentId:"doc",spaceId:"space",clientInstanceId:"client",operationId:"operation"};
 const request={kind:"canvas-original-open" as const,...owner,linkId:"image"};
 const response={kind:"canvas-original-reply" as const,documentId:owner.documentId,clientInstanceId:owner.clientInstanceId,operationId:owner.operationId,status:"progress" as const,verified:1,total:3};
 const validate=new Ajv().compile(schema);expect(validate(request)).toBe(true);expect(validate(response)).toBe(true);
 expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(request))).toEqual(request);
 expect(decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(response))).toEqual(response);
});
