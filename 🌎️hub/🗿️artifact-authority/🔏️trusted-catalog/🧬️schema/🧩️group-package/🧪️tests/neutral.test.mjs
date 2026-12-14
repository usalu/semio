import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "../🔣️.json" with {type:"json"};
import catalog from "../../🔣️.json" with {type:"json"};
import transport from "../../🧩️group-transport/🔣️.json" with {type:"json"};
import groupFixture from "../../🧩️group-transport/🧪️tests/🔣️.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};
import {trustedReleaseGroupOwnerDigestV1} from "../../🧩️group-transport/🔏️owner/🟦️.ts";
import {trustedReleaseGroupDurableOwnerDigestV1} from "../../🧩️group-transport/🔏️owner/🏠️durable/🟦️.ts";

test("shared grouped package cases require the checked evidence",()=>{
 const ajv=new Ajv({strict:true}),defs=structuredClone(catalog);delete defs.$ref;ajv.addSchema(defs);ajv.addSchema(transport);const check=ajv.compile(schema),db=new Database(":memory:"),group=groupFixture.transport,digest=trustedReleaseGroupOwnerDigestV1(group);
 try{for(const row of cases.cases){const p=structuredClone(cases.package);let module=structuredClone(p.pluginModule);switch(row.mutation){case "wrong-owner":p.groupOwnerSha256="0".repeat(64);break;case "wrong-evidence":p.groupEvidenceSha256="0".repeat(64);break;case "wrong-plugin":p.pluginId="other";break;case "wrong-group":p.group.factories[0].component="other";break;case "wrong-module":p.pluginModule.sha256="0".repeat(64);break;case "module-collision":p.pluginModule.path=p.group.descriptor.path;module=structuredClone(p.pluginModule);break;case "representative":p.component=p.group.factories[0].componentFile;break;case "extra":p.untrusted=true;break;}
  const paths=db.query("SELECT lower(json_extract(value, ?2)) p FROM json_each(?1, ?3) UNION ALL SELECT lower(json_extract(value, ?4)) FROM json_each(?1, ?3) UNION ALL SELECT lower(json_extract(value, ?5)) FROM json_each(?1, ?3)").all(JSON.stringify(group),"$.componentFile.path","$.factories","$.descriptorFile.path","$.browserActor.path").map(x=>x.p);paths.push(group.descriptor.path.toLowerCase());
  const valid=check(p)&&p.groupEvidenceSha256===digest&&p.groupOwnerSha256===trustedReleaseGroupDurableOwnerDigestV1(group)&&p.pluginId===group.pluginId&&p.packageId===group.packageId&&JSON.stringify(p.group)===JSON.stringify(group)&&JSON.stringify(p.pluginModule)===JSON.stringify(module)&&!paths.includes(p.pluginModule.path.toLowerCase());expect(valid,row.mutation).toBe(row.accepted);
 }}finally{db.close();}
});
