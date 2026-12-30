/** 🌐 Constructs the same-source proof module for its virtual browser location. */
import {readFileSync} from 'node:fs';import {resolve} from 'node:path';
export function browserProofSource(){const text=readFileSync(resolve(import.meta.dirname,'ifc-composite-owned-proof.ts'),'utf8'),start=text.indexOf('interface ProofEntity');if(start<0)throw Error('Missing proof body');return `import {Ifc4NameOwner} from "../🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts";
import {Ifc4GeometryGraph} from "../🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/📖️reader/🟦️.ts";
import {decodeIfc2x3} from "../🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🟦️.ts";
import {Ifc2x3NameOwner} from "../🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts";
import {Ifc2x3GeometryGraph} from "../🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📐️geometry/📖️reader/🟦️.ts";
import {IfcStepReader} from "../🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step-reader.ts";
import {prepareIfcStepSource} from "../🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step-source.ts";
import {ifcCheckpoint,IfcStepError} from "../🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/control.ts";
`+text.slice(start)}
