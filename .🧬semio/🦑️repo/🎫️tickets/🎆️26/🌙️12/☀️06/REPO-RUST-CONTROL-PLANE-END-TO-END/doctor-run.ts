import {runDoctorCliV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/⌨️command/🟦️.ts";
const code=await runDoctorCliV1(process.cwd(),["--json"],process.env,()=>{});
process.exit(code);
