import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import schema from "../🔣️.json" with {type:"json"};
import catalog from "../../🔣️.json" with {type:"json"};
import transport from "../../🧩️group-transport/🔣️.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};

test("mixed bundle envelope is closed over exact group and canonical closure",async()=>{
 const ajv=new Ajv({strict:true});for(const s of [catalog,transport,await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🔣️.json").json(),await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧬️schema/🔣️.json").json()]){const v=structuredClone(s);if(v.$id!==transport.$id)delete v.$ref;ajv.addSchema(v)}const validate=ajv.compile(schema),db=new Database(":memory:"),expected=cases.bundle.packages[0];
 try{for(const row of cases.cases){const bundle=structuredClone(cases.bundle);let proof=expected;switch(row.mutation){case "version":bundle.schemaVersion=4;break;case "missing-group-proof":proof=null;break;case "group-tamper":bundle.packages[0].group.codecOwner="viewers";break;case "duplicate-package":bundle.packages[1].pluginId=bundle.packages[0].pluginId;break;case "bad-closure":bundle.profiles[0].selectedClosureSha256="0".repeat(64);break;case "bad-target":bundle.profiles[0].openTargets[0].target.appId="wrong";break;case "extra":bundle.extra=true;break;}
  const profile=bundle.profiles[0],parts=[Buffer.from("semio/hub/trusted-profile-selected-closure/v1\0")],count=Buffer.alloc(4);count.writeUInt32BE(profile.selectedClosure.length);parts.push(count);for(const id of profile.selectedClosure)for(const text of [id.pluginId,id.packageId,id.version]){const bytes=Buffer.from(text),length=Buffer.alloc(8);length.writeBigUInt64BE(BigInt(bytes.length));parts.push(length,bytes)}const digest=createHash("sha256").update(Buffer.concat(parts)).digest("hex"),unique=db.query("SELECT count(DISTINCT json_extract(value, ?2)) n FROM json_each(?1, ?3)").get(JSON.stringify(bundle),"$.pluginId","$.packages").n===bundle.packages.length,selection=profile.openTargets[0],owner=bundle.packages.find(p=>p.pluginId===selection.package.pluginId),valid=validate(bundle)&&proof!==null&&JSON.stringify(bundle.packages[0])===JSON.stringify(proof)&&unique&&digest===profile.selectedClosureSha256&&owner?.openTargets.some(t=>JSON.stringify(t)===JSON.stringify(selection.target));expect(Boolean(valid),row.mutation).toBe(row.accepted);
 }}finally{db.close()}
});
