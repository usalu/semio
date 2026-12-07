/** 🔬️ Independently checks the dated ticket inventory fixture using Ajv and a path table. */
import Ajv from "ajv";
import { readFileSync } from "node:fs";

const fixture=JSON.parse(readFileSync(process.argv[2],"utf8"));
const schema={type:"object",required:["documents","ordered"],additionalProperties:false,properties:{
 documents:{type:"array",items:{type:"object",required:["year","month","day","slug","parent","title"],additionalProperties:false,properties:{
  year:{type:"integer"},month:{type:"integer",minimum:1,maximum:12},day:{type:"integer",minimum:1,maximum:31},
  slug:{type:"string",pattern:"^[A-Z-]+(?:/[A-Z-]+)*$"},parent:{type:"string"},title:{type:"string"}
 }}},
 ordered:{type:"array",items:{type:"string"}}
}};
const validate=new Ajv().compile(schema);
if(!validate(fixture))throw Error(JSON.stringify(validate.errors));
const order=row=>[row.year,row.month,row.day];
const coordinate=(row,path=row.slug)=>[...order(row),path].join("/");
const table=new Map(fixture.documents.map(row=>[coordinate(row),row]));
function visible(row){
 if(row.title==="invalid")return false;
 const ancestor=row.slug.slice(0,row.slug.lastIndexOf("/"));
 if(!row.slug.includes("/"))return true;
 const parent=table.get(coordinate(row,ancestor));
 const deeper=fixture.documents.some(candidate=>coordinate(candidate).startsWith(coordinate(row,ancestor)+"/")&&candidate.slug.split("/").length<row.slug.split("/").length);
 if(!parent)return !deeper;
 return row.parent===parent.slug&&visible(parent);
}
const result=fixture.documents.filter(visible).sort((a,b)=>
 a.year-b.year||a.month-b.month||a.day-b.day||(a.slug<b.slug?-1:Number(a.slug>b.slug))).map(row=>row.slug);
if(JSON.stringify(result)!==JSON.stringify(fixture.ordered)) throw Error(JSON.stringify(result));
console.log(JSON.stringify({visible:result,totalDocuments:fixture.documents.length}));
