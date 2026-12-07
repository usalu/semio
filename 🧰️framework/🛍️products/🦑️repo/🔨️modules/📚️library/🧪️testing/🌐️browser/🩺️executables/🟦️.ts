import schema from "../🧬️schema/🔣️.json" with {type:"json"};
const policy=schema.definitions.Policy.const;

/** 🩺️ Asks the installed browser registry for its platform-specific executables without treating a directory as readiness. */
export function browserExecutableProbeV1(module:string):string{return `(${verifyBrowserExecutables})(require,${JSON.stringify(module)},${JSON.stringify(policy.executables)}).catch(error=>{console.error(error);process.exitCode=1;});`;}
import verifyBrowserExecutables from "./🟨️.cjs";
