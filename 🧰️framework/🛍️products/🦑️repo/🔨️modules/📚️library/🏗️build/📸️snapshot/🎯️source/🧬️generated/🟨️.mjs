import table from "./🔣️.json" with { type: "json" };
import { storeReceiptOutputV1 } from "../../../🧾️store-receipt/🟨️.mjs";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

const family = id => { const row = table.families.find(candidate => candidate.id === id); if (!row) throw refuseBuildV1("invalid","snapshot.unknown-generated-target-family",{id:String(id)}); return row; };
const escape = text => text.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");
const fill = (template, values) => template.replace(/\{(\w+)\}/gu, (whole, key) => Object.hasOwn(values, key) ? values[key] : whole);
const expression = row => new RegExp("^" + row.name.split(/(\{\w+\})/u).map(part => /^\{\w+\}$/u.test(part) ? "(?<" + part.slice(1, -1) + ">" + table.variables[part.slice(1, -1)] + ")" : escape(part)).join("") + "$", "u");

/** 🏷️ The name one generated target family gives to one set of variables (variant, renderer, transport, profile).
 * @see ./🔣️.json */
export const generatedTargetNameV1 = (id, values) => fill(family(id).name, values);

/** 📤️ The declared outputs of one generated target, `{receipt}` standing for its store receipt below the project root.
 * @see ./🔣️.json */
export const generatedTargetOutputsV1 = (id, values) => family(id).outputs.map(output => output === "{receipt}" ? storeReceiptOutputV1(generatedTargetNameV1(id, values)) : fill(output, values));

/** 🔎️ The family of an owner whose name matches one target name, with the variables it names and its outputs; nothing when the owner generates no such target.
 * @see ./🔣️.json */
export function matchGeneratedTargetV1(owner, target) {
  for (const row of table.families) {
    const match = row.owner === owner ? expression(row).exec(target) : null;
    if (match) return { id: row.id, values: { ...match.groups }, outputs: generatedTargetOutputsV1(row.id, match.groups) };
  }
  return undefined;
}
