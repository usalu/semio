import {type BuildMode} from "../../../🏗️build/🎚️mode/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {isTestLevel,type TestLevel} from "../../🎚️budget/🟦️.ts";
import policySchema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🦀️ Binds a Cargo invocation to its exact caller-owned execution policy; `assertionThreads` is the number of test threads the owner planned from its admitted share (the caller's own `--test-threads` wins), applied at every level.
 * @see ../🛤️native/🎚️test-policy/🦀️.rs the native reader of the same policy */
export type CargoTestPolicyV1 = Readonly<{version:1;mode:BuildMode;manifestPath:string;targetDirectory:string;buildDirectory:string;leaseDirectory:string;nextest:boolean;configPath:string;level:TestLevel;assertionBudgets:Readonly<Record<TestLevel,number>>;buildBudgetMs:number;assertionThreads:number;artifactDirectory:string;retainArtifacts:boolean;coverageEnabled:boolean;coveragePath:string|null;rustMinStack:string}>;

/** 📖️ Refuses absent or malformed execution policies before starting a compiler. */
export function readCargoTestPolicyV1(environment:Readonly<Record<string,string|undefined>>):CargoTestPolicyV1 {
  const serialized=environment.SEMIO_CARGO_TEST_POLICY;
  if(!serialized) throw Error("Explicit Cargo test policy required");
  const policy=admitPolicy(JSON.parse(serialized)),level=isTestLevel(environment.SEMIO_TEST_LEVEL)?environment.SEMIO_TEST_LEVEL:policy.level;
  return {...policy,level,coverageEnabled:environment.SEMIO_COVERAGE===undefined?policy.coverageEnabled:environment.SEMIO_COVERAGE==="1"};
}

/** 🛡️ Admits one decoded policy against the schema. */
function admitPolicy(value:unknown):CargoTestPolicyV1 { const errors=validateJsonSchemaSubset(policySchema,value);if(errors.length)throw Error(`Invalid Cargo test policy: ${errors.join("; ")}`);return value as CargoTestPolicyV1; }
