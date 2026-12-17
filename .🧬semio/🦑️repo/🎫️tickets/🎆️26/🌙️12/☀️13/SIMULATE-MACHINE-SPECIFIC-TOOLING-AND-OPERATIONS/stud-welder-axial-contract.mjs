import {readFile} from "node:fs/promises";

export const row=JSON.parse(await readFile(import.meta.dir+"/stud-welder-axial-contact.json","utf8"));
const {radius:fusionRadius,...fusion}=row.fusion;
export const settings={...row.stud,fusionRadius,...fusion,...row.machine};
export const tool=Object.keys(settings);
export const arrays={ratedCurrent:2,ratedDuration:2,bodySize:3,bodyOffset:3,datum:3,tableMin:3,tableMax:3,clampMin:3,clampMax:3};
export const signed=new Set(["bodyOffset","datum","tableMin","tableMax","clampMin","clampMax"]);
export const booleans=new Set(["contactConfirmed","cleanSurfaceConfirmed","clampConfirmed"]);
export const authored=["datum","tableMin","tableMax","clampMin","clampMax",...booleans];
export const fields=[...tool,...authored];
export const paramUnit=key=>["currentAmps","ratedCurrent"].includes(key)?"ElectricCurrent":["durationSeconds","ratedDuration"].includes(key)?"Duration":"Length";
export const paramId=key=>({radius:"studRadius",length:"studLength",currentAmps:"weldCurrent",durationSeconds:"weldDuration"}[key]??key);
export const term=(key,i)=>paramId(key)+(arrays[key]===2?["Min","Max"][i]:arrays[key]===3?["X","Y","Z"][i]:"");
export const measure={measure:"studWelderAxial",...settings,datum:row.datum,
    tableMin:row.fixture.table[0],tableMax:row.fixture.table[1],clampMin:row.fixture.clamp[0],clampMax:row.fixture.clamp[1],
    contactConfirmed:row.fixture.contactConfirmed,cleanSurfaceConfirmed:row.fixture.cleanSurfaceConfirmed,clampConfirmed:row.fixture.clampConfirmed,
};
export const recipe={recipe:"studWelderAxial",...Object.fromEntries(tool.map(k=>[k,arrays[k]?Array.from({length:arrays[k]},(_,i)=>term(k,i)):paramId(k)]))};
export const snake=s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
