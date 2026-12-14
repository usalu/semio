import {strict as assert} from "node:assert";
import {Base64EncodeCursor} from "./../../../../../../../🧰️framework/🔨️modules/🚪️io/🔤️base64/🟦️.ts";
const input=new TextEncoder().encode("hello"),cursor=new Base64EncodeCursor(input,8);while(!cursor.complete)cursor.advance({workUnits:2,copyBytes:4,capacityBytes:8});assert.equal(new TextDecoder().decode(cursor.takeOutput()!),Buffer.from(input).toString("base64"));console.log("Base64 export oracle passed");
