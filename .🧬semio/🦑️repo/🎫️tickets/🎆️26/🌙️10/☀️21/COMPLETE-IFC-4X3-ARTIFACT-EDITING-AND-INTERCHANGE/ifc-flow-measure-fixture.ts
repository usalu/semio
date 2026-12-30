import { makeMepFixture } from "./ifc-mep-measure-fixture.ts";
import vectors from "./ifc-flow-measure-cases.json";

/** 🚰 Adds explicit and project flow properties backed by a metre-cubed per second derived unit. */
export async function makeFlowFixture(){
  const source=await makeMepFixture();
  const records=[
    "#9940=IFCSIUNIT(*,.TIMEUNIT.,$,.SECOND.);",
    "#9941=IFCDERIVEDUNITELEMENT(#6,3);",
    "#9942=IFCDERIVEDUNITELEMENT(#9940,-1);",
    "#9943=IFCDERIVEDUNIT((#9941,#9942),.VOLUMETRICFLOWRATEUNIT.,$,$);",
    ...vectors.rows.map(row=>"#"+row.id+"=IFCPROPERTYSINGLEVALUE('Air flow',$,IFCVOLUMETRICFLOWRATEMEASURE("+row.before+"),"+(row.explicit?"#"+vectors.unitId:"$")+");"),
    "#9946=IFCPROPERTYSET('0BBBBPPPPPPPPPPPPPPPPP',$,'Flow',$,(#9944,#9945));",
    "#9947=IFCRELDEFINESBYPROPERTIES('0RRRRBBBBBRRRRRRRRRRRR',$,$,$,(#16),#9946);",
  ];
  return source.replace(/(#7=IFCUNITASSIGNMENT\(\(.+?)(\)\);)/,"$1,#9940,#9943$2")
    .replace(/ENDSEC;\s*END-ISO-10303-21;/,records.join("\n")+"\nENDSEC;\nEND-ISO-10303-21;");
}

/** 🌊 Builds the exact source expected after editing both flow rates. */
export function expectedFlowSource(source:string){
  for(const row of vectors.rows) source=source.replace("IFCVOLUMETRICFLOWRATEMEASURE("+row.before+")","IFCVOLUMETRICFLOWRATEMEASURE("+row.after+")");
  return source;
}
