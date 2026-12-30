import {resolve} from "node:path";
import {text} from "./ifc-faceted-type-fixture.ts";
(await import("./ifc-faceted-type-overlay.ts")).register();
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io"),{parseIfc4x3Step}=await import(resolve(root,"step.ts")),{previewIfc4x3Type}=await import(resolve(root,"type-preview.ts"));
const duplicate=text.replace("#1155= IFCSHAPEREPRESENTATION(#5,'Body','SolidModel',(#1152));","#1155= IFCSHAPEREPRESENTATION(#5,'Body','SolidModel',(#1152,#1152));");if(duplicate===text)throw Error("fixture");
const snap=await parseIfc4x3Step(duplicate);
for(const maxValues of [2200,2400,2600,2800,3000,3200,3400,3600,3800]){let entered=0;const out=await previewIfc4x3Type(snap,202n,{maxValues,batchSize:4096,progress:e=>{if(e.phase==="type-facets"&&e.completed===0)entered++;}});console.log(JSON.stringify({maxValues,entered,meshes:out.artifact?.length??0,diagnostics:out.diagnostics.map(d=>d.code)}));}
