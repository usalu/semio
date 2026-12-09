import { cpSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync, rmSync } from "node:fs";
import { createHash } from "node:crypto";
import { tmpdir } from "node:os";
import { join, dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";
const root = "/Users/ueli/Documents/semio";
const lib = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗄️stdio-ledger/🟦️.ts");
const { stdioArtifactLedger, stdioRunStructuralGate } = await import(pathToFileURL(lib).href);
const plugin = "✏️s/🔌️plugins/🗄️stdio";
const template = {
  definition_version: 1, id: "s.stdio.ARTIFACT", artifact: "ARTIFACT", directory: "ARTIFACT", dependencies: [],
  standards: [{ id: "s.stdio.ARTIFACT.standard.r1", revision: "r1", normative_source: null, publication_date: null, source_checksum: null, redistribution_status: "unknown", clauses_or_features: [], status: "draft" }],
  profiles: [{ id: "s.stdio.ARTIFACT.standard.r1.profile.p", standard: "s.stdio.ARTIFACT.standard.r1", profile: "p", status: "x" }],
  source_dialects: [{ id: "s.stdio.ARTIFACT.standard.r1.dialect.d", standard: "s.stdio.ARTIFACT.standard.r1", dialect: "d", registered_code_points: ["cp1"], status: "x" }],
  representations: [{ id: "s.stdio.ARTIFACT.standard.r1.representation.rep", standard: "s.stdio.ARTIFACT.standard.r1", representation: "rep", mimes: ["application/x-ARTIFACT"], extensions: [".ARTIFACT"], is_binary: false, aliases: [], neutral: false, status: "x" }],
  codecs: [{ id: "s.stdio.ARTIFACT.standard.r1.codec.c.v1", status: "unimplemented", from: "s.stdio.ARTIFACT.standard.r1.dialect.d", to: "s.stdio.ARTIFACT.standard.r1.dialect.d", executable_registration: false }],
  mutations: [{ id: "s.stdio.ARTIFACT.mutation.m.v1", status: "unimplemented", executable_registration: false }],
  inferences: [{ id: "s.stdio.ARTIFACT.inference.i.v1", status: "unimplemented", executable_registration: false }],
  resources: [{ id: "s.stdio.ARTIFACT.resource.r", external_reference_policy: "deny", status: "x" }],
  localized_descriptors: [{ id: "s.stdio.ARTIFACT.localization.en", locale: "en", name: "n", description: "d", status: "x" }, { id: "s.stdio.ARTIFACT.localization.de", locale: "de", name: "n", description: "d", status: "x" }],
  conformance_suites: [{ id: "s.stdio.ARTIFACT.suite.s", status: "x", fixtures: ["s.stdio.ARTIFACT.fixture.f"] }],
  runtime_capabilities: [{ id: "s.stdio.ARTIFACT.standard.r1.representation.r", category: "representation", descriptor: "d", claims: [{ namespace: "mime", value: "application/x-ARTIFACT" }, { namespace: "extension", value: ".ARTIFACT" }] }],
  support_ledger: { normative_source: null, publication_date: null, source_checksum: null, redistribution_status: "unknown", clauses_or_features: [], profiles: ["s.stdio.ARTIFACT.standard.r1.profile.p"], registered_code_points: ["cp1"], read: "unimplemented", write: "unimplemented", lossless: "unimplemented", canonical: "unimplemented", validators: [], mutations: ["s.stdio.ARTIFACT.mutation.m.v1"], inferences: ["s.stdio.ARTIFACT.inference.i.v1"], fixtures: ["s.stdio.ARTIFACT.fixture.f"] },
};
const names = ["epw", "txt", ...Array.from({ length: 34 }, (_, i) => "art" + String(i).padStart(2, "0"))];
const baseEdits = {
  epw: [{ pointer: ["representations", 0, "mimes"], set: [] }, { pointer: ["runtime_capabilities", 0, "claims"], set: [{ namespace: "extension", value: ".epw" }] }],
  txt: [{ pointer: ["representations", 0, "mimes"], set: ["text/plain"] }, { pointer: ["runtime_capabilities", 0, "claims", 0, "value"], set: "text/plain" }],
};
const mutations = [
  { id: "baseline", artifact: "art00", edits: [] },
  { id: "bad-version", artifact: "art00", edits: [{ pointer: ["definition_version"], set: 2 }] },
  { id: "unknown-field", artifact: "art01", edits: [{ pointer: ["extra"], set: 1 }] },
  { id: "missing-field", artifact: "art01", edits: [{ pointer: ["codecs"], delete: true }] },
  { id: "missing-and-unknown", artifact: "art02", edits: [{ pointer: ["codecs"], delete: true }, { pointer: ["extra"], set: 1 }] },
  { id: "bad-id", artifact: "art03", edits: [{ pointer: ["id"], set: "s.stdio.Wrong" }] },
  { id: "bad-ledger-state", artifact: "art04", edits: [{ pointer: ["support_ledger", "read"], set: "bogus" }] },
  { id: "implemented-without-evidence", artifact: "art04", edits: [{ pointer: ["support_ledger", "read"], set: "implemented" }] },
  { id: "bad-ledger-profiles", artifact: "art05", edits: [{ pointer: ["support_ledger", "profiles"], set: ["s.stdio.art05.standard.r1.profile.zz"] }] },
  { id: "empty-standards", artifact: "art06", edits: [{ pointer: ["standards"], set: [] }] },
  { id: "bad-revision", artifact: "art06", edits: [{ pointer: ["standards", 0, "revision"], set: "R 1" }] },
  { id: "bad-locale", artifact: "art07", edits: [{ pointer: ["localized_descriptors", 0, "locale"], set: "fr" }] },
  { id: "bad-dependency", artifact: "art08", edits: [{ pointer: ["dependencies"], set: ["s.stdio.unknown-artifact"] }] },
  { id: "self-dependency", artifact: "art09", edits: [{ pointer: ["dependencies"], set: ["s.stdio.art09"] }] },
  { id: "dependency-cycle", artifact: "art10", edits: [{ pointer: ["dependencies"], set: ["s.stdio.art11"] }], more: [{ artifact: "art11", edits: [{ pointer: ["dependencies"], set: ["s.stdio.art10"] }] }] },
  { id: "valid-dependency", artifact: "art12", edits: [{ pointer: ["dependencies"], set: ["s.stdio.art13"] }] },
  { id: "bad-dialect-id", artifact: "art14", edits: [{ pointer: ["source_dialects", 0, "id"], set: "s.stdio.art14.standard.r1.dialect.z" }] },
  { id: "no-extension", artifact: "art15", edits: [{ pointer: ["representations", 0, "extensions"], set: [] }] },
  { id: "extension-without-dot", artifact: "art15", edits: [{ pointer: ["representations", 0, "extensions"], set: ["x"] }] },
  { id: "dup-mime", artifact: "art16", edits: [{ pointer: ["representations", 0, "mimes"], set: ["a/b", "a/b"] }] },
  { id: "mime-claimed-twice", artifact: "art17", edits: [{ pointer: ["representations", 0, "mimes"], set: ["application/x-art18"] }, { pointer: ["runtime_capabilities", 0, "claims"], set: [{ namespace: "mime", value: "application/x-art18" }, { namespace: "extension", value: ".art17" }] }] },
  { id: "bad-codec-status", artifact: "art18", edits: [{ pointer: ["codecs", 0, "status"], set: "weird" }] },
  { id: "bad-codec-from", artifact: "art19", edits: [{ pointer: ["codecs", 0, "from"], set: "s.stdio.nowhere" }] },
  { id: "codec-native-factory", artifact: "art20", edits: [{ pointer: ["codecs", 0, "native_factory"], set: { factory_id: "a" } }] },
  { id: "codec-native-factory-ok", artifact: "art20", edits: [{ pointer: ["codecs", 0, "native_factory"], set: { factory_id: "a", artifact_kind: "b", artifact_schema: "c", extension: "d", pack_schema_hash: "e", runtime_capability_id: "f" } }] },
  { id: "empty-claims", artifact: "art21", edits: [{ pointer: ["runtime_capabilities", 0, "claims"], set: [] }] },
  { id: "bad-claim-namespace", artifact: "art21", edits: [{ pointer: ["runtime_capabilities", 0, "claims", 0, "namespace"], set: "zzz" }] },
  { id: "bad-category", artifact: "art22", edits: [{ pointer: ["runtime_capabilities", 0, "category"], set: "zzz" }] },
  { id: "unclaimed-representation", artifact: "art22", edits: [{ pointer: ["runtime_capabilities", 0, "claims", 0, "value"], set: "application/x-other" }] },
  { id: "empty-resources", artifact: "art23", edits: [{ pointer: ["resources"], set: [] }] },
  { id: "bad-nullable", artifact: "art24", edits: [{ pointer: ["support_ledger", "normative_source"], set: 5 }] },
  { id: "bad-fixture", artifact: "art25", edits: [{ pointer: ["conformance_suites", 0, "fixtures"], set: ["s.stdio.art25.fixture.zz"] }] },
  { id: "bad-bool", artifact: "art26", edits: [{ pointer: ["codecs", 0, "executable_registration"], set: "yes" }] },
  { id: "gltf-mutation", artifact: "art27", edits: [{ pointer: ["artifact"], set: "gltf" }, { pointer: ["id"], set: "s.stdio.gltf" }], skipBodyRename: true },
  { id: "epw-with-mime", artifact: "epw", edits: [{ pointer: ["representations", 0, "mimes"], set: ["x/y"] }, { pointer: ["runtime_capabilities", 0, "claims"], set: [{ namespace: "mime", value: "x/y" }, { namespace: "extension", value: ".epw" }] }] },
  { id: "txt-without-plain", artifact: "txt", edits: [{ pointer: ["representations", 0, "mimes"], set: ["x/y"] }, { pointer: ["runtime_capabilities", 0, "claims", 0, "value"], set: "x/y" }] },
];
function apply(value, edit) {
  let cursor = value;
  for (const key of edit.pointer.slice(0, -1)) cursor = cursor[key];
  const last = edit.pointer.at(-1);
  if (edit.delete) delete cursor[last]; else cursor[last] = edit.set;
}
const sha = (text) => createHash("sha256").update(text).digest("hex");
const results = [];
for (const mutation of mutations) {
  const temp = mkdtempSync(join(tmpdir(), "semio-stdio-oracle-"));
  try {
    const base = join(temp, plugin);
    mkdirSync(join(base, "📇️registry"), { recursive: true });
    writeFileSync(join(base, "📇️registry/🔣️.json"), JSON.stringify({ artifact_definition_paths: names.map((name) => `../🗿️artifacts/${name}/📜️artifact-definition.json`) }, null, 2));
    for (const name of names) {
      const document = JSON.parse(JSON.stringify(template).replaceAll("ARTIFACT", name));
      for (const edit of baseEdits[name] ?? []) apply(document, edit);
      for (const edit of [{ artifact: mutation.artifact, edits: mutation.edits }, ...(mutation.more ?? [])]) if (edit.artifact === name) for (const one of edit.edits) apply(document, one);
      const target = join(base, "🗿️artifacts", name, "📜️artifact-definition.json");
      mkdirSync(dirname(target), { recursive: true });
      writeFileSync(target, JSON.stringify(document, null, 2));
      writeFileSync(join(dirname(target), "🟦️.ts"), 'import "./📜️artifact-definition.json";\nexport { definition }\n');
    }
    mkdirSync(join(base, "📇️registry"), { recursive: true });
    writeFileSync(join(base, "📇️registry/🦀️.rs"), "pub fn format_descriptors() {}\npub fn artifact_definitions() {}\n");
    const run = (fn, keep) => { try { const value = JSON.stringify(fn(), null, 2); return keep ? { ok: value } : { ok: true }; } catch (e) { return { error: e.message }; } };
    results.push({ id: mutation.id, artifact: mutation.artifact, edits: mutation.edits, more: mutation.more ?? [], ledger: run(() => stdioArtifactLedger(temp), mutation.id === "baseline"), quick: run(() => stdioRunStructuralGate(temp, "quick")), codec: run(() => stdioRunStructuralGate(temp, "codec")) });
  } finally { rmSync(temp, { recursive: true, force: true }); }
}
writeFileSync(process.argv[2], JSON.stringify({ template, names, baseEdits, mutations: results }, null, 1) + "\n");
console.log(results.map((r) => r.id + ": " + (r.ledger.ok ? "ok" : r.ledger.error.slice(0, 110)) + " | quick " + (r.quick.ok ? "ok" : "err")).join("\n"));
