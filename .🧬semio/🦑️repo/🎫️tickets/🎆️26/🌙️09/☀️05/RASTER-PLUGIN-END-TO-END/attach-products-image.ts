/** 🧷️ Attaches the detached products cache image through the repository's own ensure operation. */
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { ensureProductsImageAttachedV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🗄️cache/🧷️products-image/🟦️.ts";

console.log(await ensureProductsImageAttachedV1(findWorkspaceRoot(import.meta.dirname)));
