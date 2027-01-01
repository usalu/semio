/** 🔬 Reports exact STEP decimal vertex identity and unmatched boiler edges. */
import {IfcStepReader} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step-reader.ts";
import {prepareIfcStepSource} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step-source.ts";
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";

const path="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/tessellation-with-pixel-texture.ifc";
const source=await Bun.file(path).text(),snapshot=await parseIfc4x3Step(source),reader=new IfcStepReader(await prepareIfcStepSource(source,{}),{});
reader.enableOwnedCoordinateCapture();
await reader.take("ISO-10303-21");await reader.take(";");await reader.take("HEADER");await reader.take(";");
for(const name of ["FILE_DESCRIPTION","FILE_NAME","FILE_SCHEMA"]){if(await reader.word()!==name)throw Error("header");await reader.args();await reader.take(";");}
await reader.take("ENDSEC");await reader.take(";");await reader.take("DATA");await reader.take(";");
while(!await reader.is("ENDSEC"))await reader.entity();
const rows=reader.takeOwnedCoordinateCapture().get(49n)!;
const normalize=(text:string)=>{const m=/^([+-]?)([0-9]+)\.([0-9]*)(?:[Ee]([+-]?[0-9]+))?$/u.exec(text);if(!m)throw Error("decimal");let n=BigInt(m[2]!+m[3]!)*(m[1]==="-"?-1n:1n),e=Number(m[4]??0)-m[3]!.length;if(n===0n)return "0";while(n%10n===0n){n/=10n;e++;}return n+"e"+e;};
const keys=new Map<string,number>(),first:number[]=[],remap=rows.map((row,i)=>{const key=row.map(normalize).join(","),previous=keys.get(key);if(previous!==undefined)return previous;keys.set(key,i);first.push(i);return i;});
const item=snapshot.entities.find(e=>e.id===48n)!,value=item.args[3];if(value?.kind!=="aggregate")throw Error("triangles");
const edges=new Map<string,{directions:string[];original:string[]}>();
for(const row of value.value){if(row.kind!=="aggregate")throw Error("triangle");const ids=row.value.map(v=>{if(v.kind!=="integer")throw Error("index");return Number(v.value)-1;});for(let i=0;i<3;i++){const a=ids[i]!,b=ids[(i+1)%3]!,x=remap[a]!,y=remap[b]!,key=x<y?x+":"+y:y+":"+x,edge=edges.get(key)??{directions:[],original:[]};edge.directions.push(x+":"+y);edge.original.push((a+1)+":"+(b+1));edges.set(key,edge);}}
const unpaired=[...edges.values()].filter(edge=>edge.directions.length!==2||edge.directions[0]!==edge.directions[1]!.split(":").reverse().join(":"));
console.log(JSON.stringify({sourcePoints:rows.length,exactUnique:first.length,unpaired:unpaired.length,examples:unpaired.slice(0,8)},null,2));
