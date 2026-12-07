/** 📍️ Resolves inference Source coordinates without opening policy or implementation data. */
import {dirname,join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

export const TARGET_EXECUTION_SCHEMA = "🏗️build/🏃️execution/🧬️schema/🔣️.json";
export const TARGET_WORK_SCHEMA = "🏗️build/🏃️execution/🧬️schema/⚖️work.json";
export const TARGET_CACHE_SCHEMA = "🏗️build/🏃️execution/🧬️schema/💾️cache.json";
export const LIBRARY_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../..");
export const LIBRARY_URL = pathToFileURL(join(LIBRARY_ROOT,"🟨️.mjs")).href;
export const RUNTIME_COMPONENT_MODULE = "🕸️dependencies/🧩️runtime/🟨️.mjs";
export const NATIVE_HOST_MODULE="🎮️playground/🖥️native-host/🟨️.mjs";
export const COMPONENT_DEPLOYMENT_MODULE = "📇️catalog/🚚️deployment/🟨️.mjs";
export const INSTALLATION_IDENTITY_MODULE = "../../../../🔨️modules/🪪️identity/📁️installation/🟨️.mjs";
export const INSTALLATION_IDENTITY_SCHEMA = "../../../../🔨️modules/🪪️identity/📁️installation/🧬️schema/🔣️.json";
export const BROWSER_SESSION_MODULE = "../../../💻️os/🔨️modules/🧑‍💻dev/⚙️engine/🧭️selection/🟨️.mjs";
export const PLAYGROUND_COMPOSITION_MODULE = "../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧩️composition/🟨️.mjs";
export const SOURCE_INPUT_MODULE = "🕸️dependencies/🟦️typescript/🟨️.mjs";
export const COMMAND_INPUT_MODULE = "⚡️caching/📥️inference/🟨️.mjs";
export const OWNER_ARGUMENTS_MODULE = "🏗️build/📤️arguments/🟨️.mjs";
export const PROJECT_INPUT_MODULE = "🏗️build/📥️inputs/🟨️.mjs";
export const BUILD_MODE_MODULE = "🏗️build/🎚️mode/🟨️.mjs";
export const BUILD_MODE_API = "../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
export const OBSERVATION_MODULE = "🏗️build/👁️observation/🟨️.mjs";
export const CARGO_EXECUTION_MODULE="../../../../🔨️modules/🏃️process/🧪️testing/🦀️cargo/🏃️execution/🟦️.ts";
export const CARGO_EXECUTION_SCHEMA="../../../../🔨️modules/🏃️process/🧪️testing/🦀️cargo/🏃️execution/🧬️schema/🔣️.json";
export const SCRIPT_PROVIDER_DESIGNATION="🏃️process/🔌️providers/🔣️.json";
export const SCRIPT_PROVIDER_DESIGNATION_SCHEMA="🏃️process/🔌️providers/🧬️schema/🔣️.json";
