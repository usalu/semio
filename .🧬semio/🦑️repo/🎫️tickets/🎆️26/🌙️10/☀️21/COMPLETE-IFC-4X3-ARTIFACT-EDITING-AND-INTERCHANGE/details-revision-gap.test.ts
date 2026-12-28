import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {getValueByPointer} from "fast-json-patch";
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {ifc4x3Catalog} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📚️catalog/🟦️.ts";
import {declaredValueMutation} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/🟦️.ts";
const input=JSON.parse(readFileSync(new URL("./details-revision-gap.json",import.meta.url),"utf8"));
const modelUrl=new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/📚️examples/🎬️demo/🏗️.ifc",import.meta.url);
test("diagnostic: an unfenced displayed ordinal can address another entity after reorder",async()=>{
 const snapshot=await parseIfc4x3Step(readFileSync(modelUrl,"utf8"));
 const row=Number(input.path.split("/")[2]);
 expect(snapshot.entities[row].id.toString()).toBe(input.intendedId);
 const entities=[...snapshot.entities];[entities[row],entities[input.otherPosition]]=[entities[input.otherPosition],entities[row]];
 const reordered={...snapshot,entities};
 expect(getValueByPointer(reordered,`/entities/${row}/id`).toString()).toBe(input.displacedId);
 const mutation=declaredValueMutation(reordered,ifc4x3Catalog,{kind:"set",path:["entities",row,"args",2,"value"],value:input.value});
 expect(mutation.id.toString()).toBe(input.displacedId);
 expect(input.displayedRevision).not.toBe(input.admittedRevision);
});
