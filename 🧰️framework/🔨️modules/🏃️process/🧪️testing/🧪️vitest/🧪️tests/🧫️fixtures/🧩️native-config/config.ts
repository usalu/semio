import {fileURLToPath} from "node:url";
import {configValue} from "./parameter.ts";

if(configValue.value!==42)throw Error("Transitive configuration was not transformed");
export default {
 resolve:{alias:{"@native-config-value":fileURLToPath(new URL("./parameter.ts",import.meta.url))}},
 test:{include:[fileURLToPath(new URL("./runner.test.ts",import.meta.url))]},
};
