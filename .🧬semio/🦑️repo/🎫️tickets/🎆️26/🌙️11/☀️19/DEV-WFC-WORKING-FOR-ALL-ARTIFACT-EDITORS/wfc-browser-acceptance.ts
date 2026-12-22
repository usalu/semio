import { createWfcScenario } from "../../../🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/wfc-browser-scenario.ts";

const index = process.argv.indexOf("--variant");
const variant = process.env.SEMIO_ACCEPTANCE_VARIANT ?? (index < 0 ? undefined : process.argv[index + 1]);
if (!variant) throw new Error("A WFC variant is required");
export const timeTravelScenarioV1 = createWfcScenario(variant, false, false, true);
