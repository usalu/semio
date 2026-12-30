const path = require("node:path");

const owner = "semio-s-artifact-stdio-pdf-snapshot-carrier";
const crate = "semio_s_artifact_stdio_pdf_snapshot_carrier";
const manifest = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🧬️carrier/📦️packages/🦀️rust/Cargo.toml";
const normal = value => typeof value === "string" ? path.normalize(value).replaceAll("\\", "/") : null;

function verifyUnit(capture, receipt, spec) {
  const units = capture.graph?.units?.filter(unit =>
    unit.packageName === spec.owner && unit.platform === "wasm32-wasip2" &&
    unit.kind === "library" && unit.operation === "build"
  );
  const unit = units?.length === 1 ? units[0] : null;
  const profile = unit?.compilerProfile;
  const profileMatches = profile && profile.name === "dev" && profile.opt_level === "s" &&
    profile.codegen_units === 16 && profile.lto === "thin" &&
    profile.debug_assertions === true && profile.overflow_checks === true;
  if (!profileMatches) throw Error("Carrier unit graph profile mismatch");

  if (typeof capture.sourceRoot !== "string" || !path.isAbsolute(capture.sourceRoot)) throw Error("Carrier graph identity mismatch");
  const expectedManifest = path.join(capture.sourceRoot, spec.manifest);
  const expectedEntry = path.join(path.dirname(expectedManifest), "🦀️.rs");
  const graphIdentityMatches = normal(unit.manifest) === normal(expectedManifest) &&
    unit.name === spec.crate && typeof unit.packageId === "string" &&
    unit.packageId.endsWith("#" + spec.owner + "@0.1.0") && normal(unit.entry) === normal(expectedEntry);
  if (!graphIdentityMatches) throw Error("Carrier graph identity mismatch");

  const byId = new Map(capture.graph.units.map(item => [item.id, item]));
  const pending = [...(capture.graph.roots ?? [])];
  const seen = new Set();
  while (pending.length) {
    const id = pending.pop();
    if (seen.has(id)) continue;
    seen.add(id);
    for (const dependency of byId.get(id)?.dependencies ?? []) pending.push(dependency.unit);
  }
  if (!seen.has(unit.id)) throw Error("Carrier graph is not reachable");

  const rows = receipt.units?.filter(({ message }) =>
    message?.reason === "compiler-artifact" && message.package_id === unit.packageId &&
    normal(message.manifest_path) === normal(unit.manifest) &&
    normal(message.target?.src_path) === normal(unit.entry) && message.target?.name === unit.name &&
    message.target.kind?.includes("lib") &&
    message.filenames?.some(file => typeof file === "string" && file.replaceAll("\\", "/").includes("/wasm32-wasip2/"))
  );
  const row = rows?.length === 1 ? rows[0] : null;
  const observed = row?.message.profile;
  const receiptProfileMatches = observed && observed.opt_level === "s" &&
    observed.debug_assertions === true && observed.overflow_checks === true;
  if (!receiptProfileMatches) throw Error("Carrier receipt mismatch");

  const files = new Set(row.message.filenames.map(normal));
  const artifactName = new RegExp("^lib" + spec.crate + "(?:-[a-f0-9]+)?\\.rlib$");
  const found = row.artifacts?.some(artifact => {
    const target = typeof artifact.path === "number" ? receipt.strings?.[artifact.path] : artifact.path;
    return typeof target === "string" && files.has(normal(target)) &&
      target.replaceAll("\\", "/").includes("/wasm32-wasip2/") && path.isAbsolute(target) &&
      artifactName.test(path.basename(target)) && /^[a-f0-9]{64}$/.test(artifact.sha256 ?? "");
  });
  if (!found) throw Error("Carrier local artifact mismatch");
}

function verifyCarrier(capture, receipt) {
  return verifyUnit(capture, receipt, { owner, crate, manifest });
}

module.exports = { verifyCarrier, verifyUnit };
