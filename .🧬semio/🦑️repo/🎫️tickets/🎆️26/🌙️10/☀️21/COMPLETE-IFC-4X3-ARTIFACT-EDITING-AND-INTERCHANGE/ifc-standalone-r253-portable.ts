import {relative} from "node:path";
import {plan as frozenPlan} from "./ifc-isolation-section-portable.ts";
export {updates} from "./ifc-isolation-section-portable.ts";
export const plan=frozenPlan.map(entry=>({...entry,file:relative(process.cwd(),entry.file).replaceAll("\\","/")}));
