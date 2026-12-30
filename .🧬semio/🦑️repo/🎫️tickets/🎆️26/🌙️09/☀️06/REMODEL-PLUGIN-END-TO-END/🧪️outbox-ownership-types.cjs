const ts = require("typescript");
const fs = require("node:fs");
const path = require("node:path");
const file = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";
const tree = ts.createSourceFile(file, fs.readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true);
const state = tree.statements.find(node => ts.isTypeAliasDeclaration(node) && node.name.text === "ArtifactState");
const member = state.type.members.find(node => node.name?.getText(tree) === "exactLocalEnvelopes");
const owner = tree.statements.find(node => ts.isTypeAliasDeclaration(node) && node.name.text === "OwnedExactEnvelopeV1");
const source = `type MutationEnvelope = { id: string }; type ExactWireMutationEnvelope = { readonly mutation_id: string };
${owner?.getText(tree) ?? ""}
type State = { exactLocalEnvelopes: ${member.type.getText(tree)} };
declare const state: State, key: MutationEnvelope, envelope: ExactWireMutationEnvelope;
const charge = { bytes: 42, messages: 1, remaining: 2 };
state.exactLocalEnvelopes.set(key, { envelope, bytes: 42, messages: 1, charge });
const held = state.exactLocalEnvelopes.get(key)!;
if (held.charge) held.charge.remaining -= 1;
held.capturePermit = Symbol(); held.captureRetirement = "withhold"; held.captureDraining = true;
delete held.capturePermit; delete held.captureRetirement; delete held.captureDraining;
// @ts-expect-error exact envelope identity is immutable
held.envelope = envelope;
// @ts-expect-error retained byte charge is immutable
held.bytes = 3;
// @ts-expect-error only defined retirement actions are valid
held.captureRetirement = "other";
`;
const virtual = path.resolve("archive-ownership-type-test.ts");
const options = { strict: true, noEmit: true, skipLibCheck: true, target: ts.ScriptTarget.ES2022, types: [] };
const host = ts.createCompilerHost(options);
const read = host.readFile.bind(host), exists = host.fileExists.bind(host);
host.readFile = name => path.resolve(name) === virtual ? source : read(name);
host.fileExists = name => path.resolve(name) === virtual || exists(name);
const program = ts.createProgram([virtual], options, host);
const errors = ts.getPreEmitDiagnostics(program);
if (errors.length) {
  console.error(ts.formatDiagnosticsWithColorAndContext(errors, { getCurrentDirectory: () => process.cwd(), getCanonicalFileName: x => x, getNewLine: () => "\n" }));
  process.exitCode = 1;
} else console.log("owned outbox metadata is mutable while envelope and charge fields remain constrained");
