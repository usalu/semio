import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import schema from "../🔣️.json" with {type:"json"};
import rosterSchema from "../📜️portable-roster/🔣️.json" with {type:"json"};
import indexSchema from "../🗃️index/🔣️.json" with {type:"json"};
import catalog from "../../🔣️.json" with {type:"json"};
import transport from "../../🧩️group-transport/🔣️.json" with {type:"json"};
import moduleSchema from "../../../../../🏗️bootstrap/🧾️provenance/🗃️bootstrap-bundle/🧩️grouped-module/🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {trustedReleaseGroupOwnerDigestV1} from "../../🧩️group-transport/🔏️owner/🟦️.ts";
import {trustedReleaseGroupDurableOwnerDigestV1} from "../../🧩️group-transport/🔏️owner/🏠️durable/🟦️.ts";

test("portable release witness binds the exact cut, factory evidence and module facts",()=>{
 const ajv=new Ajv({strict:true}),defs=structuredClone(catalog);delete defs.$ref;for(const s of [defs,rosterSchema,transport,moduleSchema])ajv.addSchema(s);const validate=ajv.compile(schema),validateIndex=ajv.compile(indexSchema),db=new Database(":memory:"),sha=b=>createHash("sha256").update(b).digest("hex"),record=fixture.releaseWitness;
 try{expect(validateIndex(fixture.index)).toBe(true);for(const name of fixture.cases){const w=structuredClone(fixture.witness);switch(name){case "cut":w.roster.sourceCutDigest="0".repeat(64);break;case "component":w.roster.members[0].componentFile.sha256="0".repeat(64);break;case "actor":w.roster.members[0].actor.sha256="0".repeat(64);break;case "compiler":w.roster.members[0].compiler.receiptSha256="0".repeat(64);break;case "module":w.module.files[0].sha256="0".repeat(64);break;case "path":w.roster.members[0].compiler.originalArtifact.path="/host/private";break;case "owner":w.groupOwnerSha256="0".repeat(64);break;case "evidence":w.groupEvidenceSha256="0".repeat(64);break;case "extra":w.untrusted=true;break;}const bytes=Buffer.from(`${JSON.stringify(w)}\n${name==="bytes"?" ":""}`),same=record.byteLength===bytes.length&&record.sha256===sha(bytes),r=w.roster,t=w.transport,apps=db.query("SELECT count(*) n,count(DISTINCT a.value) unique_n FROM json_each(?1, ?2) f JOIN json_each(f.value, ?3) a").get(JSON.stringify(t),"$.factories","$.apps"),valid=validate(w)&&same&&r.sourceCutDigest===t.sourceCutDigest&&r.pluginId===t.pluginId&&r.packageId===t.packageId&&w.groupOwnerSha256===trustedReleaseGroupDurableOwnerDigestV1(t)&&w.groupEvidenceSha256===trustedReleaseGroupOwnerDigestV1(t)&&apps.n===apps.unique_n;expect(valid,name).toBe(name==="exact");}}finally{db.close()}
});

test("portable creation preference identifies an actual factory app",()=>{
 const ajv=new Ajv({strict:true}),defs=structuredClone(catalog);
 delete defs.$ref;
 for(const entry of [defs,rosterSchema,transport,moduleSchema])ajv.addSchema(entry);
 const validate=ajv.compile(schema),db=new Database(":memory:");
 const retained=fixture.witness.transport.factories[0].apps[0];
 try{
  for(const [appId,expected] of [[retained,true],["foreign-editor",false],[null,false]]){
   const witness={...fixture.witness,creationTarget:appId===null?null:{appId,artifactKind:"test.doc",artifactSchema:"test.doc.v1"}};
   const row=db.query("SELECT COUNT(*) AS n FROM json_each(?1,'$.factories') f JOIN json_each(f.value,'$.apps') a WHERE a.value=?2").get(JSON.stringify(witness.transport),appId);
   expect(validate(witness)&&row.n===1).toBe(expected);
  }
 }finally{db.close();}
});
