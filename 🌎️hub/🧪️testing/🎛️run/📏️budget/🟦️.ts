import {TEST_LEVEL_BUDGET_MS,type TestLevel} from "../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/🎚️budget/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const cad=schema.definitions.Policy.const.cadRoot;
export const HUB_CAD_ROOT_TEST_MILLISECONDS_V1=cad.testMilliseconds;
/** ⏱️ The named CAD root test alone carries its declared finite budget beneath the existing Original. */
export function hubVitestBudgetsV1(request:Readonly<{scenario:string;backend:string|null;level:TestLevel;arguments:readonly string[]}>,enabled:boolean):Readonly<{cadRoot:boolean;testMs:number;phaseMs:number}>{
 const args=request.arguments,canonical=args[0]===`--testNamePattern=${cad.selector}`&&(args.length===1||args.length===2&&/^--reporter=(?:default|basic|dot|verbose)$/u.test(args[1]!)),cadRoot=enabled&&request.scenario==="two-client-document"&&request.backend==="sqlite"&&canonical;
 return cadRoot?{cadRoot,testMs:cad.testMilliseconds,phaseMs:cad.phaseMilliseconds}:{cadRoot,testMs:TEST_LEVEL_BUDGET_MS[request.level],phaseMs:TEST_LEVEL_BUDGET_MS[request.level]};
}
