import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "../🔣️.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};
import group from "../../🧩️group-transport/🧪️tests/🔣️.json" with {type:"json"};
import {trustedReleaseGroupOwnerDigestV1} from "../../🧩️group-transport/🔏️owner/🟦️.ts";
import {trustedReleaseGroupDurableOwnerDigestV1} from "../../🧩️group-transport/🔏️owner/🏠️durable/🟦️.ts";

test("selected member neutral data is the unique checked app projection",()=>{
 const validate=new Ajv({strict:true}).compile(schema),db=new Database(":memory:"),digest=trustedReleaseGroupOwnerDigestV1(group.transport),durable=trustedReleaseGroupDurableOwnerDigestV1(group.transport);try{expect(validate(cases.proof)).toBe(true);for(const row of cases.cases){const proof=structuredClone(cases.proof);switch(row.mutation){case "group":proof.groupOwnerSha256="0".repeat(64);break;case "evidence":proof.groupEvidenceSha256="0".repeat(64);break;case "descriptor":proof.groupDescriptor.sha256="0".repeat(64);break;case "app":proof.selectedApp="missing";break;case "wrong-member":proof.member=structuredClone(group.transport.factories[0]);break;case "component":proof.member.componentFile.sha256="0".repeat(64);break;case "actor":proof.member.browserActor.sha256="0".repeat(64);break;case "extra":proof.member.hostPath="/secret";break;}
  const found=db.query(`SELECT f.value member FROM json_each(?1,'$.factories') f JOIN json_each(f.value,'$.apps') a WHERE a.value=?2`).all(JSON.stringify(group.transport),proof.selectedApp),valid=validate(proof)&&proof.groupOwnerSha256===durable&&proof.groupEvidenceSha256===digest&&JSON.stringify(proof.groupDescriptor)===JSON.stringify(group.transport.descriptor)&&found.length===1&&JSON.stringify(JSON.parse(found[0].member))===JSON.stringify(proof.member);expect(valid,row.name).toBe(row.accepted);
 }}finally{db.close();}
});
