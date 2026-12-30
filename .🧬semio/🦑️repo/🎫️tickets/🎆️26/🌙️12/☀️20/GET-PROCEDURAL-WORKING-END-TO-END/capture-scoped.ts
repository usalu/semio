/** 📸️ One source snapshot whose lock settlement covers the named workspaces only, through the capture and the scoped settler the component build uses: `capture-scoped.ts <Cargo.toml relative to the root>...` prints one JSON line.
 * @see ./check-from-capture.py */
import { captureCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { scopedSnapshotLockSettlerV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts";
import { cargoWorkspaceForManifest } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";

const manifests = process.argv.slice(2), controller = new AbortController(), report = (text: string): void => { process.stderr.write(text + "\n"); };
process.once("SIGINT", () => controller.abort(new Error("capture cancelled")));
const snapshot = await captureCheckoutSnapshotV1({ workspace: process.cwd(), signal: controller.signal, onEvent: report, settle: scopedSnapshotLockSettlerV1({ manifests, workspaceManifest: (stage, manifest) => cargoWorkspaceForManifest(stage, manifest).manifest, unresolved: "refuse" }) });
process.stdout.write(JSON.stringify({ root: snapshot.root, digest: snapshot.digest }) + "\n");
process.exit(0);
