import { resolve } from "node:path";
import type { IfcValue } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import type { IfcIoControl } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/control.ts";

const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const { ifc4x3Catalog } = await import(root+"/🧬️schema/📚️catalog/🟦️.ts");
const { checkIfcValueDomainSteps } = await import(resolve(root,"🧪️prototype/../../../../../📚️catalog/⚖️domain/🟦️.ts"));
const { ifcNumber } = await import(root+"/🚪️io/step.ts");
const { runIfcIoSteps } = await import(root+"/🚪️io/control.ts");

export async function validateScalar(ifcType: string, value: IfcValue, control: IfcIoControl) {
  try {
    await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog,{kind:"named",name:ifcType},value),control,"source-property-domain");
    if (["IFCPOSITIVELENGTHMEASURE","IFCPOSITIVEPLANEANGLEMEASURE","IFCPOSITIVERATIOMEASURE"].includes(ifcType)) return ifcNumber(value)>0;
    if (ifcType==="IFCNORMALISEDRATIOMEASURE") return ifcNumber(value)>=0 && ifcNumber(value)<=1;
    return true;
  } catch (error) {
    control.signal?.throwIfAborted();
    if (error instanceof Error && error.message.startsWith("ifc-domain-")) return false;
    throw error;
  }
}
