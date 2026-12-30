import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
/** 🧰 Authors mass, time and shared control properties on the demo wall. */
export async function makeMeasureFixture():Promise<string> {
 let source=await readFile(resolve(root,"📚️examples/🎬️demo/🏗️.ifc"),"utf8");source=source.replace("#7=IFCUNITASSIGNMENT((#6));","#7=IFCUNITASSIGNMENT((#6,#9920,#9921));");
 source=source.replace(/ENDSEC;\s*END-ISO-10303-21;/,"#9910=IFCPROPERTYSINGLEVALUE('Mass',$,IFCMASSMEASURE(12.5),#9920);\n#9911=IFCPROPERTYSINGLEVALUE('Time',$,IFCTIMEMEASURE(2.5),$);\n#9912=IFCPROPERTYSINGLEVALUE('Control',$,IFCLABEL('unchanged'),$);\n#9913=IFCPROPERTYSET('0PPPPPPPPPPPPPPPPPPPPP',$,'Pset',$,(#9910,#9911,#9912));\n#9914=IFCRELDEFINESBYPROPERTIES('0RRRRRRRRRRRRRRRRRRRRR',$,$,$,(#16),#9913);\n#9915=IFCPROPERTYSINGLEVALUE('Shared',$,IFCMASSMEASURE(9.),$);\n#9916=IFCPROPERTYSET('0SSSSSSSSSSSSSSSSSSSSS',$,'Shared A',$,(#9915));\n#9917=IFCPROPERTYSET('0TTTTTTTTTTTTTTTTTTTTT',$,'Shared B',$,(#9915));\n#9918=IFCRELDEFINESBYPROPERTIES('0UUUUUUUUUUUUUUUUUUUUU',$,$,$,(#16),#9916);\n#9919=IFCRELDEFINESBYPROPERTIES('0VVVVVVVVVVVVVVVVVVVVV',$,$,$,(#16),#9917);\n#9920=IFCSIUNIT(*,.MASSUNIT.,.KILO.,.GRAM.);\n#9921=IFCSIUNIT(*,.TIMEUNIT.,$,.SECOND.);\nENDSEC;\nEND-ISO-10303-21;");
 return source;
}
if(import.meta.main) await Bun.write(process.argv[2]!,await makeMeasureFixture());
