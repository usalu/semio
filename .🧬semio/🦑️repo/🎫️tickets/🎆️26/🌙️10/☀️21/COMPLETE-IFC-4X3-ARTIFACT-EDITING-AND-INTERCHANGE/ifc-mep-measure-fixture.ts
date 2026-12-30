import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import vectors from "./ifc-mep-measure-cases.json";

const sample=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/📚️examples/🎬️demo/🏗️.ifc");
export const mepRows=vectors.rows.map((row,index)=>({...row,id:9910+index,unitId:9920+index}));

/** 🔌 Builds a compact six-measure IFC file with explicit and project SI units. */
export async function makeMepFixture(){
  const source=await readFile(sample,"utf8");
  const units=mepRows.map(row=>"#"+row.unitId).join(",");
  const properties=mepRows.map(row=>"#"+row.id).join(",");
  const records=mepRows.flatMap(row=>[
    "#"+row.unitId+"=IFCSIUNIT(*,."+row.unit+".,"+(row.prefix?"."+row.prefix+".":"$")+",."+row.si+".);",
    "#"+row.id+"=IFCPROPERTYSINGLEVALUE('"+row.name+"',$,"+row.type+"("+row.before+"),"+(row.explicit?"#"+row.unitId:"$")+");",
  ]);
  records.push("#9930=IFCPROPERTYSET('0PPPPPPPPPPPPPPPPPPPPP',$,'MEP test',$,("+properties+"));",
    "#9931=IFCRELDEFINESBYPROPERTIES('0RRRRRRRRRRRRRRRRRRRRR',$,$,$,(#"+vectors.product+"),#9930);");
  return source.replace("#7=IFCUNITASSIGNMENT((#6));","#7=IFCUNITASSIGNMENT((#6,"+units+"));")
    .replace(/ENDSEC;\s*END-ISO-10303-21;/,records.join("\n")+"\nENDSEC;\nEND-ISO-10303-21;");
}

/** 🪡 Produces the exact source expected after editing the native MEP scalars. */
export function expectedMepSource(source:string){
  for(const row of mepRows) source=source.replace(row.type+"("+row.before+")",row.type+"("+row.after+")");
  return source;
}
