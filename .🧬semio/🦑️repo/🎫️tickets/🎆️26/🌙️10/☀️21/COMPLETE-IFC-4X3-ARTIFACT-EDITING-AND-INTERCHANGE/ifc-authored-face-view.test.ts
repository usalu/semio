/** 🧪 Specifies the partial-face presentation boundary without admitting the solid. */
import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import Ajv from "ajv";
import {Triangle,Vector3} from "three";
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {readIfcAxisAlignedAdvancedCap} from "./ifc-axis-aligned-advanced-cap.ts";
import {authoredFacePresentation} from "./ifc-authored-face-view.ts";
import contract from "./ifc-authored-face-view-cases.json";
import schema from "./ifc-authored-face-view.schema.json";
const source=await Bun.file(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc")).text();
test("authored face presentation remains distinct from unsupported solid",async()=>{
 expect(new Ajv({strict:true}).validate(schema,contract)).toBe(true);
 expect(createHash("sha256").update(source).digest("hex")).toBe(contract.source);
 const graph=new Map((await parseIfc4x3Step(source)).entities.map(e=>[e.id,e]));
 const face=readIfcAxisAlignedAdvancedCap(id=>graph.get(id),115n);
 let area=0;for(const ids of face.triangles){const [a,b,c]=ids.map(i=>new Vector3(...face.positions[i]!));area+=new Triangle(a,b,c).getArea()}
 expect(Math.abs(area-1)).toBeLessThan(1e-14);
 const result=authoredFacePresentation({source:contract.source,product:"181",item:"180",face:"115",faceCertified:true,placementAuthorized:true,styleAuthorized:true,current:true,cancelled:false});
 expect(result).toEqual({mode:"authored-face-only",solid:"unsupported",trim:"unresolved",product:"181",item:"180",face:"115",labels:contract.labels,selectable:false,measurable:false,exportable:false});
 expect(createHash("sha256").update(source).digest("hex")).toBe(contract.source);
});
test("missing or stale proof refuses presentation",()=>{
 const valid={source:contract.source,product:"181",item:"180",face:"115",faceCertified:true,placementAuthorized:true,styleAuthorized:true,current:true,cancelled:false};
 for(const change of [{source:"other"},{product:"182"},{item:"181"},{face:"104"},{faceCertified:false},{placementAuthorized:false},{styleAuthorized:false},{current:false},{cancelled:true}])expect(authoredFacePresentation({...valid,...change})).toBeUndefined();
});
