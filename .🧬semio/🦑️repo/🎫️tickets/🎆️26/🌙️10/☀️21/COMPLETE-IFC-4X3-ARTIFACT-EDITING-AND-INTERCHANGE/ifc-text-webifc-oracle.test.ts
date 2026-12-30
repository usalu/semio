import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {verifyIfcTextProperties} from "./ifc-text-webifc-oracle.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),encode=(text:string)=>new TextEncoder().encode(text);
const addition=String.raw`#10001= IFCPROPERTYSINGLEVALUE('Inspection note',$,IFCTEXT('First line\X2\000A00D8\X0\resund \X4\0001F3D7\X0\\X2\000A\X0\Keep ''quoted'' details.'),$);
#10002= IFCPROPERTYSINGLEVALUE('External identifier',$,IFCIDENTIFIER('SN-42/\X2\00D6\X0\'),$);
#10003= IFCPROPERTYSET('0BBBBBBBBBBBBBBBBBBBBC',$,'ExchangeText',$,(#10001,#10002));
#10004= IFCRELDEFINESBYPROPERTIES('0BBBBBBBBBBBBBBBBBBBBD',$,$,$,(#16),#10003);
`;
async function synthetic(){const base=await Bun.file(resolve(root,"📚️examples/🎬️demo/🏗️.ifc")).text(),marker="ENDSEC;\nEND-ISO-10303-21;";expect(base).toContain(marker);return base.replace(marker,addition+marker)}
test("synthetic user-independent fixture resolves exact Unicode and wrappers via WebIFC",async()=>{
 const source=await synthetic(),result=await verifyIfcTextProperties(encode(source));expect(result.parser).toBe("WebIFC 0.0.81");expect(result.occurrenceId).toBe(16);expect(result.setId).toBe(10003);expect(result.propertyIds).toEqual([10001,10002]);expect(result.sha256).toMatch(/^[a-f0-9]{64}$/);
});
test("rejects wrong value, wrong wrapper and nonprivate occurrence",async()=>{
 const source=await synthetic();
 for(const bad of [source.replace("IFCTEXT(","IFCLABEL("),source.replace("SN-42/","WRONG/"),source.replace("(#16),#10003","(#16,#12),#10003")]){expect(bad).not.toBe(source);await expect(verifyIfcTextProperties(encode(bad))).rejects.toThrow()}
});
test("rejects another occurrence relation and shared property identity",async()=>{
 const source=await synthetic(),marker="ENDSEC;\nEND-ISO-10303-21;";
 for(const extra of ["#10005= IFCRELDEFINESBYPROPERTIES('0BBBBBBBBBBBBBBBBBBBBA',$,$,$,(#12),#10003);\n","#10005= IFCPROPERTYSET('0BBBBBBBBBBBBBBBBBBBBA',$,'Other',$,(#10001));\n"]){const bad=source.replace(marker,extra+marker);await expect(verifyIfcTextProperties(encode(bad))).rejects.toThrow()}
});

test("rejects set attached to a type and duplicate named properties",async()=>{
 const source=await synthetic(),marker="ENDSEC;\nEND-ISO-10303-21;";
 const type="#10005= IFCWALLTYPE('0BBBBBBBBBBBBBBBBBBBBA',$,'Type',$,$,(#10003),$,$,$,.NOTDEFINED.);\n";
 await expect(verifyIfcTextProperties(encode(source.replace(marker,type+marker)))).rejects.toThrow("type");
 const duplicate=source.replace("'External identifier'","'Inspection note'");await expect(verifyIfcTextProperties(encode(duplicate))).rejects.toThrow();
});
