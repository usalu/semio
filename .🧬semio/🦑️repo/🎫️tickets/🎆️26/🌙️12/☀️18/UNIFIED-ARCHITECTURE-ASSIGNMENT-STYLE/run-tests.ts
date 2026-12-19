import { verifyHighriseAssignmentContentV1 } from "../../../../../../../🎓️teaching/🏛️architecture/🌆️highrise/📝️assignment/🧪️tests/🟦️.ts";
import highrise from "../../../../../../../🎓️teaching/🏛️architecture/🌆️highrise/📝️assignment/🧪️tests/🟦️.ts";
import { verifyTypologyAssignmentContentV1 } from "../../../../../../../🎓️teaching/🏛️architecture/🏙️typology/📝️assignment/🧪️tests/🟦️.ts";
import typology from "../../../../../../../🎓️teaching/🏛️architecture/🏙️typology/📝️assignment/🧪️tests/🟦️.ts";
import { verifyParametrizationAssignmentContentV1 } from "../../../../../../../🎓️teaching/🏛️architecture/📐️parametric/📝️assignment/🧪️tests/🟦️.ts";
import parametrization from "../../../../../../../🎓️teaching/🏛️architecture/📐️parametric/📝️assignment/🧪️tests/🟦️.ts";
import { verifyEnergyAssignmentContentV1 } from "../../../../../../../🎓️teaching/🏛️architecture/⚡️energy/📝️assignment/🧪️tests/🟦️.ts";
import { verifyLlmAssignmentContentV1 } from "../../../../../../../🎓️teaching/🏛️architecture/🤖️ai/📝️assignment/🧪️tests/🟦️.ts";

for (const [name, verify] of Object.entries({ highrise: verifyHighriseAssignmentContentV1, typology: verifyTypologyAssignmentContentV1, parametrization: verifyParametrizationAssignmentContentV1, energy: verifyEnergyAssignmentContentV1, llm: verifyLlmAssignmentContentV1 })) {
  try { verify(); console.log("[DEBUG] contract passes:", name); } catch (error) { console.log("[DEBUG] contract FAILS:", name, (error as Error).message.slice(0, 2000)); process.exitCode = 1; }
}
for (const [leaf, adapter] of Object.entries({ highrise, typology, parametrization })) {
  const scenarios = (adapter as any).scenarios ?? (adapter as any).definition?.scenarios ?? {};
  for (const [name, scenario] of Object.entries<any>(scenarios)) {
    try {
      const [oracle, subject] = await Promise.all([scenario.oracle(), scenario.subject()]);
      if (JSON.stringify(oracle) !== JSON.stringify(subject)) throw Error(JSON.stringify({ oracle, subject }).slice(0, 1500));
      console.log("[DEBUG] scenario agrees:", leaf, name);
    } catch (error) { console.log("[DEBUG] scenario FAILS:", leaf, name, (error as Error).message.slice(0, 1500)); process.exitCode = 1; }
  }
}
