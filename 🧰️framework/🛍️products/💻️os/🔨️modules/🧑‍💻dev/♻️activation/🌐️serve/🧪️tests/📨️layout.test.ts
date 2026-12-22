import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "./📨️layout.json" with {type:"json"};
import {publishLayoutReadinessV1} from "../🪪️identity/🟦️.ts";
import {readPreparedLayoutReadyV1,preparedLayoutActivationDigestV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/📨️layout-ready/🟦️.ts";

test("layout readiness follows listener proof and both custody checks",async()=>{
 expect(new Ajv().validate({type:"object",required:["version","sourceDigest","nonce","hubOrigin","port","receipt"],properties:{version:{const:1},sourceDigest:{type:"string",pattern:"^[a-f0-9]{64}$"},nonce:{type:"string",pattern:"^[a-f0-9]{64}$"},hubOrigin:{type:"string"},port:{type:"integer"},receipt:{type:"object"}},additionalProperties:false},fixture)).toBe(true);
 const order:string[]=[];let wire="";const receipt=fixture.receipt;
 await publishLayoutReadinessV1({pid:42,nonce:fixture.nonce,sourceDigest:fixture.sourceDigest,port:fixture.port,hubOrigin:fixture.hubOrigin,receipt},()=>{order.push("custody")},async()=>{order.push("listener")},()=>{order.push("activation");return receipt},value=>{order.push("publish");wire=value});
 expect(order).toEqual(["custody","listener","activation","custody","publish"]);
 expect(readPreparedLayoutReadyV1(wire.trimEnd(),{pid:42,nonce:fixture.nonce,sourceDigest:fixture.sourceDigest,profile:"release",activationSha256:preparedLayoutActivationDigestV1(receipt),hubOrigin:fixture.hubOrigin})?.port).toBe(fixture.port);
 for(const failed of ["custody","listener","activation"]){let published=false;await expect(publishLayoutReadinessV1({pid:42,nonce:fixture.nonce,sourceDigest:fixture.sourceDigest,port:fixture.port,hubOrigin:fixture.hubOrigin,receipt},()=>{if(failed==="custody")throw Error(failed)},async()=>{if(failed==="listener")throw Error(failed)},()=>failed==="activation"?{}:receipt,()=>{published=true})).rejects.toThrow();expect(published).toBe(false);}
});
