/** 🔦️ Sets the preview2 guest environment before the real component is instantiated. */
import { _setEnv } from "../../../../../../../.cache/b/p/m/browser/prototype/modules/🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/environment.js";
import { writeSync } from "node:fs";
console.log = (...values) => writeSync(1, `${values.join(" ")}\n`);
_setEnv({ SEMIO_RUNTIME_DIAGNOSTICS: "1" });
