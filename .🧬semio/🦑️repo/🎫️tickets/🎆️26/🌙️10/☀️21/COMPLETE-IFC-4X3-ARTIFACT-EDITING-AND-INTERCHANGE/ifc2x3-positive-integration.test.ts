import {test,expect} from "bun:test";
import {resolve} from "node:path";
const {parseScalarDraft}=await import(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-scalar-ui.ts"));
test("draft accepts exact positive native length and rejects zero",()=>{expect(parseScalarDraft("IFCPOSITIVELENGTHMEASURE","914.4000000000000001")).toEqual({kind:"positive-length",value:"9144000000000000001.E-16"});expect(parseScalarDraft("IFCPOSITIVELENGTHMEASURE","0")).toBeNull()});
