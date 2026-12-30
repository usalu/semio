import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import cases from "./ifc-earlier-private-label-cases.json" with { type: "json" };

export async function makeFixture(edition: "IFC4" | "IFC2X3", variant = "private"): Promise<string> {
 const fixture = cases.fixtures.find(row => row.edition === edition)!;
 let source = await readFile(fixture.fixture, "utf8");
 if (createHash("sha256").update(source).digest("hex") !== fixture.sha256) throw Error("fixture preimage");
 for (let id = 9001; id <= 9014; id++) if (new RegExp(`#${id}\\s*=`, "i").test(source)) throw Error("fixture id collision");
 if (source.includes("0PPPPPPPPPPPPPPPPPPPPP") || source.includes("0RRRRRRRRRRRRRRRRRRRRR")) throw Error("fixture guid collision");
 const owner = edition === "IFC4" ? "$" : "#9014";
 const product = edition === "IFC4" ? "30" : "17";
 if (edition === "IFC2X3") {
  const before = "#17=IFCWALL('0abcdefghijklmnopqrstu',$,'Placed Wall',$,$,#16,#12,$);";
  if (source.split(before).length !== 2) throw Error("fixture owner preimage");
  source = source.replace(before, before.replace(",$,", ",#9014,"));
 }
 const rows = [
  "#9001=IFCPROPERTYSINGLEVALUE('Reference',$,IFCLABEL('Reference A'),$);",
  `#9002=IFCPROPERTYSET('0PPPPPPPPPPPPPPPPPPPPP',${owner},'Pset_Reference',$,(#9001));`,
  `#9003=IFCRELDEFINESBYPROPERTIES('0RRRRRRRRRRRRRRRRRRRRR',${owner},$,$,(#${product}),#9002);`,
 ];
 if (edition === "IFC2X3") rows.push("#9010=IFCPERSON($,'Editor',$,$,$,$,$,$);", "#9011=IFCORGANIZATION($,'Example Org',$,$,$);", "#9012=IFCPERSONANDORGANIZATION(#9010,#9011,$);", "#9013=IFCAPPLICATION(#9011,'1','Example Editor','ExampleEditor');", "#9014=IFCOWNERHISTORY(#9012,#9013,$,.ADDED.,$,$,$,0);");
 if (variant === "property-shared") rows.push(`#9004=IFCPROPERTYSET('0SSSSSSSSSSSSSSSSSSSSS',${owner},'Pset_Other',$,(#9001));`);
 if (variant === "set-shared") rows.push(`#9004=IFCRELDEFINESBYPROPERTIES('0SSSSSSSSSSSSSSSSSSSSS',${owner},$,$,(#${product}),#9002);`);
 if (variant === "type-owned") rows.push(`#9008=IFCWALLTYPE('0UUUUUUUUUUUUUUUUUUUUU',${owner},'Type',$,$,(#9002),$,$,$,.NOTDEFINED.);`);
 if (variant === "property-dependency") rows.push("#9006=IFCPROPERTYSINGLEVALUE('Other',$,IFCLABEL('B'),$);", edition === "IFC4" ? "#9007=IFCPROPERTYDEPENDENCYRELATIONSHIP($,$,#9001,#9006,$);" : "#9007=IFCPROPERTYDEPENDENCYRELATIONSHIP(#9001,#9006,$,$,$);");
 if (variant === "wrong-type") rows[0] = rows[0]!.replace("IFCLABEL('Reference A')", "IFCTEXT('Reference A')");
 if (variant === "relation-shared") {
  const original = source.match(new RegExp(`^#${product}\\s*=.*;$`, "m"))?.[0];
  if (!original || source.includes("0TTTTTTTTTTTTTTTTTTTTT")) throw Error("fixture occurrence preimage");
  const copy = original.replace(new RegExp(`^#${product}`), "#9005").replace(/'[^']*'/, "'0TTTTTTTTTTTTTTTTTTTTT'");
  rows.push(copy); rows[2] = rows[2]!.replace(`(#${product})`, `(#${product},#9005)`);
 }
 const end = source.lastIndexOf("ENDSEC;");
 if (end < 0 || !source.slice(end).includes("END-ISO-10303-21")) throw Error("fixture DATA end");
 return source.slice(0, end) + rows.join("\n") + "\n" + source.slice(end);
}
