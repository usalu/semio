const pdfManifest = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml";
const contractManifest = "✏️s/🔌️plugins/🗄️stdio/Cargo.toml";
const packages = ["pdf17-registered-edit-tests", "pdf17-media-in-tests", "inferences", "pdf-snapshot-value-tests", "io-export", "page-editor-tests", "page-editor-authoring-tests", "pdf17-editor-test-harness", "pdf17-natural-route-tests", "pdf17-save-route-tests", "editor-kit", "editor-document", "image-route", "save-cause", "native-save", "native-save-original-tests"].map(name => `semio-s-artifact-stdio-pdf-${name}`);
export const pdfNativeCargoPrefixV1 = Object.freeze(["cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--", "test", "--manifest-path"]);

/** 🧾 The exact two logical native Cargo requests that the original caller must declare. */
export const pdfNativeCargoRequestsV1 = Object.freeze([
  Object.freeze([...pdfNativeCargoPrefixV1, pdfManifest, ...packages.flatMap(name => ["-p", name]), "--no-fail-fast"]),
  Object.freeze([...pdfNativeCargoPrefixV1, contractManifest, "-p", "semio-s-artifact-stdio-contract-editing-details", "--no-fail-fast"]),
]);
