/** 📸️ Freezes a renderer checkout or settles the native lock for a Raster component cut. */
import { captureCheckoutSnapshotV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { settleSnapshotCargoLocksV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts";
const mode = process.argv[2];
if (mode !== undefined && mode !== "--native") throw Error("Expected a renderer capture or --native");
const cargoHome = process.argv[3];
if (mode === "--native") {
    if (!cargoHome) throw Error("Native capture requires the prepared Cargo registry");
    process.env.CARGO_HOME = cargoHome;
}
const roots = ["Cargo.toml", "🌎️hub/Cargo.toml"];
const controller = new AbortController();
const cancel = () => controller.abort();
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);
try {
  const snapshot = await captureCheckoutSnapshotV1({
    workspace: process.cwd(), signal: controller.signal,
    settle: mode === "--native" ? input => settleSnapshotCargoLocksV1({
      ...input, strict: true,
      scope: { manifests: roots, workspaceManifest: (_, manifest) => manifest, unresolved: "refuse" },
    }) : false,
    onEvent: text => process.stderr.write(text + "\n"),
    onProgress: event => process.stderr.write(event.text + "\n"),
  });
  console.log(JSON.stringify({ root: snapshot.root, digest: snapshot.digest }));
} finally {
  process.off("SIGINT", cancel);
  process.off("SIGTERM", cancel);
}
