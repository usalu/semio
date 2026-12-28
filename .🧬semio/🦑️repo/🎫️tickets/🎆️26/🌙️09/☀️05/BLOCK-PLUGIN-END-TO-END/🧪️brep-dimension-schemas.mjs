import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {parsePatch,applyPatch} from "diff";
import Ajv from "ajv";
const dir=new URL("./",import.meta.url),fixture=JSON.parse(readFileSync(new URL("🔣️inline-brep-value.fixture.json",dir),"utf8"));
const roots=["◻️2d","🧊️3d","🖐️5d"].flatMap(dim=>(dim==="◻️2d"?["🔣️.json"]:["🔣️.json","🧬️mutations/🧱create-representation/🧬️schema/🔣️.json"]).map(s=>`✏️s/🔌️plugins/🧱️block/🗿️artifacts/${dim}/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/${s}`));
const patches=process.argv.includes("--live")?roots.map(newFileName=>({newFileName})):parsePatch(readFileSync(new URL("🗑️generated/brep-dimension-schemas.patch",dir),"utf8"));
for(const patch of patches){
 const original=readFileSync(patch.newFileName,"utf8"),schema=JSON.parse(process.argv.includes("--live")?original:applyPatch(original,patch));
 const mutation=!!schema.properties?.representation;
 const representation=mutation?schema.properties.representation:schema.$defs.BlockRepresentation;
 const local=mutation?representation:{...representation,$defs:schema.$defs};
 const validate=new Ajv({strict:false}).compile(local),row={id:fixture.representationId,name:"Example",description:"",tags:[],attributes:[],source:fixture.source};
 assert.ok(validate(row),JSON.stringify(validate.errors));
 assert.ok(validate({...row,source:null}));
 assert.ok(!validate({...row,source:{...row.source,unit:"inch"}}));
 assert.ok(!validate({...row,source:{...row.source,packBase64:"A==="}}));
}
assert.equal(patches.length,5);console.log("Ajv: all dimensional and 3D/5D create-mutation schemas preserve typed source and reject invalid metadata");
