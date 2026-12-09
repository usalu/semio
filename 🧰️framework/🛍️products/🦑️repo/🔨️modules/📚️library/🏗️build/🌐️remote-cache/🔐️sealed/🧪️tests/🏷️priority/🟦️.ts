/** 🏷️ Contract: the class of a request (`x-semio-priority`) is also sent on the outer request of a sealed exchange, because the admission of the server decides before it opens the seal. */
import {expect,test} from "bun:test";
import {createPrivateKey,createPublicKey,generateKeyPairSync} from "node:crypto";
import {SEALED_ROUTE_V1,createSealedFetchV1} from "../../🟦️.ts";
const PRIORITY_HEADER="x-semio-priority";

const server=(()=>{const pair=generateKeyPairSync("ed25519"),privateKey=pair.privateKey.export({type:"pkcs8",format:"der"}).toString("base64url");return createPublicKey(createPrivateKey({key:Buffer.from(privateKey,"base64url"),format:"der",type:"pkcs8"})).export({type:"spki",format:"der"}).toString("base64url");})();

async function outer(headers:Record<string,string>):Promise<Headers>{
 let seen:Headers|undefined;
 const sealed=createSealedFetchV1({group:"g1",serverKey:()=>server,fetch:(async(input:RequestInfo|URL,init?:RequestInit)=>{expect(String(input)).toEndWith(SEALED_ROUTE_V1);seen=new Headers(init?.headers);return new Response("no",{status:500});}) as unknown as typeof fetch});
 await sealed("http://store.invalid/semio/cas/"+"a".repeat(64),{method:"HEAD",headers}).catch(()=>undefined);
 return seen!;
}

test("a class on the inner request is on the outer request too, none is invented",async()=>{
 expect((await outer({[PRIORITY_HEADER]:"background"})).get(PRIORITY_HEADER)).toBe("background");
 expect((await outer({[PRIORITY_HEADER]:"foreground"})).get(PRIORITY_HEADER)).toBe("foreground");
 expect((await outer({})).has(PRIORITY_HEADER)).toBe(false);
});
