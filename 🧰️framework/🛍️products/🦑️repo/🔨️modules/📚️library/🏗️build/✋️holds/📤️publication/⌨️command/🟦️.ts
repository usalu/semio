import{resolve}from"node:path";
import{installRefusedV1}from"../🟦️.ts";

/** 🚪️ `node 🟦️.ts <checkout> [--install-despite-hold]`: the question the bootstrap scripts ask before they build anything native. Exit 0 only when this machine may install; a refusal, a missing argument and any fault end with 1, so whatever cannot be read counts as held. */
const [root,...words]=process.argv.slice(2);
try{
 if(root===undefined)throw Error("Expected the checkout / Der Checkout wird erwartet");
 if(installRefusedV1(resolve(root),(process.env.SEMIO_FLEET_STORE_ROOT??"")!=="",words,line=>console.error(line),process.env))process.exitCode=1;
}catch(error){console.error(error instanceof Error?error.message:String(error));process.exitCode=1;}
