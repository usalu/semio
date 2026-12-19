import { verifyHighriseAssignmentContentV1 } from "../../../../../../../🎓️teaching/🏛️architecture/🌆️highrise/📝️assignment/🧪️tests/🟦️.ts";
import { verifyTypologyAssignmentContentV1 } from "../../../../../../../🎓️teaching/🏛️architecture/🏙️typology/📝️assignment/🧪️tests/🟦️.ts";
import highrise from "../../../../../../../🎓️teaching/🏛️architecture/🌆️highrise/📝️assignment/🧪️tests/🟦️.ts";
import { verifyFrameJunctions } from "../../../../../../../🧰️framework/🛍️products/📓️print/🧪️tests/🧩️frame-junctions/🟦️.ts";
import frames from "../../../../../../../🧰️framework/🛍️products/📓️print/🧪️tests/🧩️frame-junctions/🟦️.ts";
import assignment from "../../../../../../../🧰️framework/🛍️products/📓️print/🧪️tests/📝️assignment/🟦️.ts";

verifyHighriseAssignmentContentV1();
verifyTypologyAssignmentContentV1();
verifyFrameJunctions();
for (const adapter of [highrise, frames, assignment]) {
  const scenarios = (adapter as any).scenarios ?? (adapter as any).definition?.scenarios ?? {};
  for (const [name, scenario] of Object.entries<any>(scenarios)) {
    const [oracle, subject] = await Promise.all([scenario.oracle(), scenario.subject()]);
    if (JSON.stringify(oracle) !== JSON.stringify(subject)) throw Error("Scenario disagrees: " + name + " " + JSON.stringify({ oracle, subject }));
    console.log("[DEBUG] scenario agrees:", name);
  }
}
console.log("[DEBUG] high-rise, typology and frame junction contracts pass");
