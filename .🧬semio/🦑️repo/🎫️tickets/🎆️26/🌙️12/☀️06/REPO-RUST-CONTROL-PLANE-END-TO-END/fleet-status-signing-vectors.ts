import {createHash,createPrivateKey,createPublicKey,randomBytes,sign} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {loadFleetSignerV1,fleetTargetV1,fleetContentHashV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";

const prefix=Buffer.from("302e020100300506032b657004220420","hex");
const seeds=[Buffer.alloc(32,0),Buffer.from("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60","hex"),Buffer.from("c5aa8df43f9f837bedb7442f31dcb7b166d38535076f094b85ce3a2e0b4458f7","hex"),randomBytes(32),randomBytes(32)];
const messages=["","a","semio","x".repeat(111),"y".repeat(112),"z".repeat(129),"🚢️ fleet\nline"];
const texts=["","abc","a".repeat(55),"a".repeat(56),"a".repeat(64),"a".repeat(111),"a".repeat(112),"a".repeat(128),"🚢️ semio"];
const signatures=seeds.map(seed=>{
 const key=createPrivateKey({key:Buffer.concat([prefix,seed]),format:"der",type:"pkcs8"}),pub=createPublicKey(key).export({type:"spki",format:"der"}).subarray(12);
 return {seed:seed.toString("hex"),publicKey:pub.toString("hex"),pkcs8:Buffer.concat([prefix,seed]).toString("base64url"),signatures:messages.map(message=>({message,signature:sign(null,Buffer.from(message),key).toString("hex")}))};
});
const root=join(tmpdir(),"fleet-vector-"+process.pid),directory=join(root,".cache","f","identity");
mkdirSync(directory,{recursive:true});
writeFileSync(join(directory,"registration.json"),JSON.stringify({originId:"g1-m01"}));
writeFileSync(join(directory,"cache-read.key"),Buffer.concat([prefix,seeds[1]!]).toString("base64url"));
const signer=loadFleetSignerV1(root,"cache-read");
const requests=signer===undefined?[]:[{audience:"cache",method:"get",target:"/status?view=fleet",now:1796578626247,nonce:"AAAAAAAAAAAAAAAAAAAAAA"},{audience:"execution",method:"GET",target:fleetTargetV1("http://192.168.178.70:8981/v1/fleet/load"),now:1796578626999,nonce:"bm9uY2Utbm9uY2Utbm9uY2U"},{audience:"cache",method:"PUT",target:"/main/cas/"+"ab".repeat(32),content:fleetContentHashV1("body"),now:1,nonce:"n"}].map(input=>({input:{...input,content:input.content??null},headers:signer.sign(input as never)}));
writeFileSync(process.argv[2]!,JSON.stringify({version:1,hashes:texts.map(text=>({text,sha256:createHash("sha256").update(text).digest("hex"),sha512:createHash("sha512").update(text).digest("hex"),base64url:Buffer.from(text).toString("base64url")})),keys:signatures,identity:{originId:"g1-m01",role:"cache-read",seed:seeds[1]!.toString("hex"),pkcs8:Buffer.concat([prefix,seeds[1]!]).toString("base64url")},requests,targets:[["http://h:1/a/b?c=d#e","/a/b?c=d"],["http://h","/"],["http://h?x=1","/?x=1"]]},null,1)+"\n");
console.log("ok",signatures.length,requests.length);
