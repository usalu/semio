import { join } from "node:path";
import { activationComponentDigestV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts";
import { COMPONENT_RECEIPT_FILE, readComponentReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🟦️.ts";

/** 🔏️ Identifies a Process publication with its complete component digest. */
export async function processActivationIdentity(directory: string) {
  return { pluginId: readComponentReceiptV1(join(directory, COMPONENT_RECEIPT_FILE)).pluginId, artifactSha256: await activationComponentDigestV1(directory) };
}
