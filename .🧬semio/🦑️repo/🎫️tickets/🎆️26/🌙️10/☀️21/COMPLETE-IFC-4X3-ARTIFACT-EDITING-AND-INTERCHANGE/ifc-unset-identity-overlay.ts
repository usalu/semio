import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
export const appFile=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
export const preimage="bfc2e7b3a16ab6fcfda779f47ba9878c5c7dd1aeb3e44cd82d35ab660cbdc406";
export function appUpdate(){const source=readFileSync(appFile,"utf8");if(createHash("sha256").update(source).digest("hex")!==preimage)throw Error("identity preimage changed");const a="if (model !== current || entity.value !== selected || selectedProperty() !== property || history.revision !== revision ||",b="if (model !== current || current.source !== source || entity.value !== selected || selectedProperty() !== property || history.revision !== revision ||";if(source.split(a).length!==2)throw Error("identity anchor");return source.replace(a,b)}
