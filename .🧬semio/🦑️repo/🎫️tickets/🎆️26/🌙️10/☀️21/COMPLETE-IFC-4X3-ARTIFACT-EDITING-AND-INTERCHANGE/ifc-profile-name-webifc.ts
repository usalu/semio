import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import c from "./ifc-profile-name-cases.json";
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");assert.equal((await Bun.file(resolve(pkg,"package.json")).json()).version,"0.0.81");const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official"),bytes=new Uint8Array(await Bun.file(resolve(root,c.fixture)).arrayBuffer()),model=api.OpenModel(bytes);
try{const relation=api.GetLine(model,c.relation),usage=api.GetLine(model,c.usage),set=api.GetLine(model,c.set),member=api.GetLine(model,c.member),profile=api.GetLine(model,c.profile);assert.deepEqual(relation.RelatedObjects.map((x:any)=>x.value),[c.occurrence]);assert.equal(relation.RelatingMaterial.value,c.usage);assert.equal(usage.ForProfileSet.value,c.set);assert.deepEqual(set.MaterialProfiles.map((x:any)=>x.value),[c.member]);assert.equal(member.Profile.value,c.profile);assert.equal(profile.ProfileName.value,c.profileName);assert.equal(profile.type,web.IFCISHAPEPROFILEDEF);console.log(JSON.stringify({version:"0.0.81",sha256:createHash("sha256").update(bytes).digest("hex"),...c}))}finally{api.CloseModel(model);api.Dispose()}
