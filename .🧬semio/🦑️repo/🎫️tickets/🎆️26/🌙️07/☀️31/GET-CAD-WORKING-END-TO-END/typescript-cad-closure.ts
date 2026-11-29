import { join } from "node:path";
import { playgroundComponentClosureV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts";

process.env.SEMIO_PLUGIN_CATALOG ??= join(process.cwd(), "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated");
for (const scope of ["boot", "full"] as const) console.log(scope, JSON.stringify([...playgroundComponentClosureV1("cad", scope)].sort()));
