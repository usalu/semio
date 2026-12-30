/** 🔍 Runs neutral export mutations against independently parsed IFC bytes. */
import {expect,test} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {join,resolve} from "node:path";
import {inspectIfcReconnectExports} from "./ifc-two-human-export-webifc.mjs";
import fixture from "./ifc-two-human-export-cases.json";
import schema from "./ifc-two-human-export.schema.json";
const capture=resolve(process.env.IFC_CAPTURE_DIR??join(import.meta.dirname,"🗑️generated"));
const input=await readFile(process.env.IFC_TWO_HUMAN_BASELINE_INPUT??join(capture,"prototype-authored-first-wall.ifc"),"utf8");
if(createHash("sha256").update(input).digest("hex")!=="a1baf7ffe489d5555c2c90dd8b996ce8befa7ca23677f7de97d660dca08569cf")throw Error("authored baseline digest mismatch");
const root="#21=IFCWALL('"+fixture.globalId+"',$,'"+fixture.names.baseline+"'";
function rename(text:string,name:string){if(text.split(root).length!==2)throw Error("authored wall fixture mismatch");return text.replace(root,"#21=IFCWALL('"+fixture.globalId+"',$,'"+name+"'");}
function add(text:string,line:string){const end="ENDSEC;\nEND-ISO-10303-21;";if(text.split(end).length!==2)throw Error("STEP end mismatch");return text.replace(end,line+"\n"+end);}
test("independent export oracle accepts only matching neutral IFC mutations",async()=>{
 expect(new Ajv2020().compile(schema)(fixture)).toBe(true);
 const dir=await mkdtemp(join(capture,"ifc-two-human-oracle-"));
 try{for(const row of fixture.cases){let baseline=input,competing=rename(input,fixture.names.competing),converged=rename(input,fixture.names.converged),foreignBefore=rename(input,fixture.names.foreign),foreignAfter=foreignBefore;
 switch(row.mutation){
 case "none":break;
 case "peer-name":competing=rename(input,"Wrong peer");break;
 case "final-name":converged=rename(input,"Wrong final");break;
 case "final-global-id":converged=converged.replace(fixture.globalId,"0KKKKKKKKKKKKKKKKKKKKK");break;
 case "duplicate-root":converged=add(converged,"#500=IFCWALL('"+fixture.globalId+"',$,'Other',$,$,#11,#20,$,.NOTDEFINED.);");break;
 case "final-type":converged=converged.replace("#21=IFCWALL(","#21=IFCSLAB(");break;
 case "final-width":converged=converged.replace("#17=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,4.,0.2);","#17=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,4.,0.4);");break;
 case "final-placement":converged=converged.replace("#1=IFCCARTESIANPOINT((0.,0.,0.));","#1=IFCCARTESIANPOINT((1.,0.,0.));");break;
 case "foreign-name":foreignAfter=rename(input,"Altered foreign");break;
 case "final-missing":converged=converged.replace(fixture.globalId,"0LLLLLLLLLLLLLLLLLLLLL");break;
 case "non-root-only":converged=add(converged.replace(fixture.globalId,"0LLLLLLLLLLLLLLLLLLLLL"),"#500=IFCMATERIAL('"+fixture.globalId+"',$,$);");break;
 default:throw Error("unknown mutation "+row.mutation);
 }
 const contents={baseline,competing,converged,foreignBefore,foreignAfter},files=Object.fromEntries(await Promise.all(Object.entries(contents).map(async([key,value])=>{const file=join(dir,key+".ifc");await writeFile(file,value);return [key,file];})));
 let accepted=true,diagnostic="";try{await inspectIfcReconnectExports(files,fixture);}catch(error){if(row.accepted)throw error;accepted=false;diagnostic=error instanceof Error?error.message:String(error);}expect({id:row.id,accepted}).toEqual({id:row.id,accepted:row.accepted});if(!row.accepted){const expected:Record<string,RegExp>={"peer-name":/target Name mismatch/,"final-name":/target Name mismatch/,"final-global-id":/target GlobalId/,"duplicate-root":/target GlobalId/,"final-type":/target type mismatch/,"final-width":/min|max|volume|triangle geometry/,"final-placement":/min|max|volume|triangle geometry/,"foreign-name":/target Name mismatch/,"final-missing":/target GlobalId/,"non-root-only":/target GlobalId/};expect(diagnostic).toMatch(expected[row.mutation]!);}
 }}finally{await rm(dir,{recursive:true,force:true});}
},30000);
