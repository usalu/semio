import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {MODULE_BRIDGE_FILE,MODULE_SHARD_DIRECTORY} from "../../../../🔌️plugin/📇️registry/📦️deployment/📋️data/🟦️.ts";
import {PREVIEW2_VENDOR_RELATIVE} from "../../../../🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";
import {FONT_ASSET} from "../../../../../../../🔨️modules/🖼️canvas/🔤️fonts/🟦️.ts";
import fixture from "./sourcing-verify.json" with {type:"json"};

import {activationComponentDigestV1,activationFilesDigest} from "../../🔖️identity/🟦️.ts";
import {nextActivationReceipt,publishActivationReceipt} from "../../🟦️.ts";
import {verifySourcingServeInstanceV1} from "../✅️sourcing/🟦️.ts";

test("Sourcing instance must match the complete verified source and receipt",async()=>{
 const schema={type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",items:{type:"object",additionalProperties:false,required:["mutation","accepted"],properties:{mutation:{enum:["none","missing-row","extra-row","source-byte","instance-byte","extension-byte","shared-byte"]},accepted:{type:"boolean"}}}}}},db=new Database(":memory:"),base=resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),ids=["sourcing","sourcing-module-beams","sourcing-module-slabs","sourcing-module-windows"];
 expect(new Ajv().validate(schema,fixture)).toBe(true);mkdirSync(base,{recursive:true});try{for(const row of fixture.cases){const root=mkdtempSync(join(base,"instance-")),source=join(root,"src"),modules=join(root,"dst"),sourceExtensions=join(root,"src-ext"),extensions=join(root,"dst-ext"),activation=join(root,"act"),font=join(root,"font");try{
 const put=(path:string,text:string)=>{mkdirSync(join(path,".."),{recursive:true});writeFileSync(path,text);};for(const id of ids){put(join(source,id,MODULE_BRIDGE_FILE),id);put(join(modules,id,MODULE_BRIDGE_FILE),id);}for(const dir of [PREVIEW2_VENDOR_RELATIVE,MODULE_SHARD_DIRECTORY]){put(join(source,dir,"support.js"),dir);put(join(modules,dir,"support.js"),dir);}put(join(sourceExtensions,"entry.js"),"extension");put(join(extensions,"entry.js"),"extension");put(font,"font");const support=new Map([[join(PREVIEW2_VENDOR_RELATIVE,"support.js"),join(source,PREVIEW2_VENDOR_RELATIVE,"support.js")],[join(MODULE_SHARD_DIRECTORY,"support.js"),join(source,MODULE_SHARD_DIRECTORY,"support.js")],[FONT_ASSET,font]]),supportDigest=await activationFilesDigest(support),sourceRows=[],instanceRows=[];for(const pluginId of ids){const digest=await activationComponentDigestV1(join(source,pluginId));sourceRows.push({pluginId,artifactSha256:createHash("sha256").update(supportDigest+digest).digest("hex"),sourceContentSha256:"a".repeat(64)});instanceRows.push({pluginId,artifactSha256:digest,sourceContentSha256:"a".repeat(64)});}if(row.mutation==="missing-row")instanceRows.pop();if(row.mutation==="extra-row")instanceRows.push({pluginId:"extra",artifactSha256:"b".repeat(64),sourceContentSha256:"a".repeat(64)});const sourceReceipt=nextActivationReceipt("sourcing","prototype",sourceRows,undefined,1);publishActivationReceipt(activation,nextActivationReceipt("sourcing","prototype",instanceRows,undefined,1));if(row.mutation==="source-byte")put(join(source,ids[0]!,MODULE_BRIDGE_FILE),"changed");if(row.mutation==="instance-byte")put(join(modules,ids[0]!,MODULE_BRIDGE_FILE),"changed");if(row.mutation==="extension-byte")put(join(extensions,"entry.js"),"changed");if(row.mutation==="shared-byte")put(join(modules,MODULE_SHARD_DIRECTORY,"support.js"),"changed");let accepted=true;try{await verifySourcingServeInstanceV1({variant:"sourcing",profile:"prototype",modules,activation,extensions},{sourceModuleRoot:source,sourceExtensionsRoot:sourceExtensions,sourceReceipt,directoryName:id=>id,fontAsset:font});}catch{accepted=false;}const oracle=Boolean(db.query("select ?1 = \"none\"").values(row.mutation)[0]![0]);expect(oracle).toBe(row.accepted);expect(accepted,row.mutation).toBe(oracle);
 }finally{rmSync(root,{recursive:true,force:true});}}}finally{db.close();}
});
