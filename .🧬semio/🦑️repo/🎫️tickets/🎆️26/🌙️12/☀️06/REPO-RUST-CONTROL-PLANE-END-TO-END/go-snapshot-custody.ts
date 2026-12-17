import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync,chmodSync} from "node:fs";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./go-snapshot-custody.json" with {type:"json"};
import {checkoutSnapshotBaseV1,checkoutSnapshotIdV1,checkoutSnapshotProtocolV1,requireCheckoutExtentV1,withExistingCheckoutExtentV1,withExistingCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {snapshotViewEnvironmentV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧷️origin/🟨️.mjs";
import {takeSnapshotSourceOptionV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🎯️source/🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts";

const fixtureSchema={type:"object",additionalProperties:false,required:["version","cases"],properties:{version:{const:1},cases:{type:"array",minItems:7,uniqueItems:true,items:{type:"object",additionalProperties:false,required:["name","root","marker","want"],properties:{name:{type:"string"},root:{enum:["lane","foreign","owned","corrupt"]},marker:{enum:["public","correct","wrong"]},cancel:{const:true},want:{enum:["declined","failed","cancelled","held"]}}}}}};
assert.equal(new Ajv().validate(fixtureSchema,fixture),true);
const db=new Database(":memory:"),oracle=db.query(`select case when ?1 then 'cancelled' when ?2 = 'public' or ?3 in ('lane','foreign') then 'declined' when ?2 = 'wrong' or ?3 = 'corrupt' then 'failed' else 'held' end as result`);
const keep=realpathSync(process.argv[2]!),base=mkdtempSync(join(keep,"go-c-"));
const protocol=checkoutSnapshotProtocolV1(),hash=(value:string)=>createHash("sha256").update(value).digest("hex");
try{
 process.env.SEMIO_LAND_CACHE=base;
 process.env.SEMIO_LAND_OVERLAY_VOLUME="off";
 const workspace=join(base,"live"),lane=join(base,"s","main");
 mkdirSync(workspace);
 mkdirSync(lane,{recursive:true});
 const source="go 1.25\n",rows="f\tgo.work\t"+hash(source)+"\t-\n",digest=hash(rows),bad=hash("foreign digest");
 const owner=checkoutSnapshotBaseV1(workspace);
 assert.ok(owner.startsWith(base),"fixture checkout store escapes ticket");
 const owned=join(owner,checkoutSnapshotIdV1(digest)),corrupt=join(owner,checkoutSnapshotIdV1(bad)),foreign=join(base,checkoutSnapshotIdV1(digest));
 for(const root of [owned,corrupt,foreign]){
  assert.ok(join(root,protocol.receiptName).length<=256);
  mkdirSync(root,{recursive:true});
 }
 writeFileSync(join(owned,"go.work"),source);
 if(process.platform!=="win32")chmodSync(join(owned,"go.work"),0o444);
 writeFileSync(join(owned,protocol.rowsName),rows);
 writeFileSync(join(owned,protocol.receiptName),JSON.stringify({version:1,origin:workspace,digest,files:1,links:0,bytes:Buffer.byteLength(source)}));

 const receiptFile=lane+".receipt.json",publicDigest="sha256:"+digest;
 writeFileSync(receiptFile,JSON.stringify({version:1,liveRoot:workspace,snapshotRoot:lane,digest:publicDigest,mode:"root"}));
 const view=snapshotViewEnvironmentV1({digest:publicDigest,liveRoot:workspace,snapshotRoot:lane,receiptFile},{});
 const task="@semio-tech/repo-launcher-go:test",selection=["run",task,"--exclude-dependencies"];
 const parsed=takeSnapshotSourceOptionV1([...selection,"--source=snapshot","--snapshot=last"]);
 assert.deepEqual(parsed,{argv:selection,choice:"snapshot",pin:"last"});
 const caller=createNativeBuildCallerCapabilitiesV1(lane,parsed.argv,"semio",view);
 assert.deepEqual(caller.arguments,["repo",...selection]);
 assert.deepEqual(caller.selection,caller.arguments);
 assert.deepEqual([caller.workspaceRoot,caller.codeRoot,caller.originalRoot],[lane,lane,workspace]);

 const roots={owned,corrupt,lane,foreign};
 const expected={version:1,entries:[{path:"go.work",kind:"file",required:true}]} as const;
 const observed:Record<string,string>={};
 for(const test of fixture.cases){
  const stop=new AbortController(),cancellation=Error("fixture cancelled");
  if("cancel" in test)stop.abort(cancellation);
  let result:string;
  try{
   const marker=test.marker==="public"?view.SEMIO_SOURCE_SNAPSHOT:test.marker==="wrong"?bad:test.root==="corrupt"?bad:digest;
   const reply=await withExistingCheckoutExtentV1(workspace,roots[test.root],marker!,expected,stop.signal,async extent=>{
    assert.equal(extent.root,owned);
    assert.equal((await requireCheckoutExtentV1(extent)).digest,digest);
    return "held";
   });
   result=reply??"declined";
  }catch(error){result=error===cancellation?"cancelled":"failed";}
  assert.equal((oracle.get(Number("cancel" in test),test.marker,test.root) as {result:string}).result,test.want,test.name);
  observed[test.name]=result;
 }
 assert.deepEqual(observed,Object.fromEntries(fixture.cases.map(test=>[test.name,test.want])));
 await assert.rejects(withExistingCheckoutSnapshotV1(workspace,lane,new AbortController().signal,async()=>assert.fail("strict owner accepted lane")));
 console.log(JSON.stringify(observed));
}finally{db.close();rmSync(base,{recursive:true,force:true});}
