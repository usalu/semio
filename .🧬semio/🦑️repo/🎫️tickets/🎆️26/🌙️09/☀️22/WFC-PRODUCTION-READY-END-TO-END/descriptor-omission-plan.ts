import { componentPassPlanV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts";
const plan=componentPassPlanV1(process.cwd(),undefined,"release");
const wfc=componentPassPlanV1(process.cwd(),new Set(["wfc"]),"release");
console.log(JSON.stringify({wfc:wfc.passes.flatMap(p=>p.packages),passes:plan.passes.length,packages:plan.passes.flatMap(p=>p.packages).filter(p=>/semio-hub-(stdio-video|stdio-documents|nest|stdio-pdf-1-[47])(-|$)/u.test(p.name))},null,2));
