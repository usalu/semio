import { readFile } from "node:fs/promises";
import vector from "./ifc-text-property-edit.json";

/** 🧰 Add an occurrence-owned IFC property set to the existing sample wall. */
export async function makeIfcTextPropertyFixture(path: string, shared = false): Promise<Buffer> {
  const source = await readFile(path, "utf8");
  const records = [
    `#${vector.property}=IFCPROPERTYSINGLEVALUE('${vector.name}',$,IFCIDENTIFIER('${vector.original}'),$);`,
    `#${vector.set}=IFCPROPERTYSET('0PPPPPPPPPPPPPPPPPPPPP',$,'${vector.setName}',$,(#${vector.property}));`,
    `#${vector.relation}=IFCRELDEFINESBYPROPERTIES('0RRRRRRRRRRRRRRRRRRRRR',$,$,$,(#${vector.product}${shared ? ",#20" : ""}),#${vector.set});`,
  ];
  if (shared) records.push("#20=IFCWALL('0CCCCCCCCCCCCCCCCCCCCC',$,'Shared occurrence',$,$,#9,#15,$,.NOTDEFINED.);");
  const tail = source.lastIndexOf("ENDSEC;");
  return Buffer.from(source.slice(0, tail) + records.join("\n") + "\n" + source.slice(tail));
}
