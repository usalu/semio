import {test,expect} from "bun:test";
import fixture from "./🔣️.json" with {type:"json"};
import {writeIconDxf} from "../🟦️.ts";
test("symbol tables own unique valid handles and preserve editable geometry",()=>{
 const lines=new TextDecoder().decode(writeIconDxf(fixture.markup)).trimEnd().split("\n");
 const groups=[] as {code:number;value:string}[];for(let i=0;i<lines.length;i+=2)groups.push({code:Number(lines[i]),value:lines[i+1]!});
 const records=[] as {type:string;groups:typeof groups}[];for(const item of groups){if(item.code===0)records.push({type:item.value,groups:[]});else records.at(-1)?.groups.push(item)}
 const tables=records.filter(row=>row.type==="TABLE"),handles=tables.map(row=>row.groups.find(x=>x.code===5)?.value);
 expect(tables.map(row=>row.groups.find(x=>x.code===2)?.value)).toEqual(fixture.tableNames);
 expect(handles.every(x=>typeof x==="string"&&/^[1-9A-F][0-9A-F]*$/.test(x))).toBe(true);
 const allHandles=groups.filter(x=>x.code===5).map(x=>x.value);expect(new Set(allHandles).size).toBe(allHandles.length);
 for(const row of records.filter(row=>row.type==="LTYPE"||row.type==="LAYER")){const own=row.groups.find(x=>x.code===330)?.value;expect(own).toBe(handles[row.type==="LTYPE"?0:1]);expect(row.groups.find(x=>x.code===5)?.value).toBeDefined()}
 expect(records.filter(row=>row.type==="LINE")).toHaveLength(1);
});
