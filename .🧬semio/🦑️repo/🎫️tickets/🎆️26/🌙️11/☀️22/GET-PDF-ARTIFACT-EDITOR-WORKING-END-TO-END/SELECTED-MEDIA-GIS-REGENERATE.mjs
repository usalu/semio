// 🧬️ Computes the entire neutral GIS chain in memory; no live writes are performed.
import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
const root = "🌎️hub/🧪️tests/🧫️fixtures";
const paths = {
  frozen: `${root}/🧊️gis-map-frozen-binding-v1/🔣️.json`,
  ledger: `${root}/🗺️gis-inference-job-v1/🔣️.json`,
  wal: `${root}/🧾️inference-wal-proof-v1/🔣️.json`,
  reconcile: `${root}/🧭️inference-job-reconcile-v1/🔣️.json`,
  approval: `${root}/🗳️gis-map-proposal-approval-v1/🔣️.json`,
  schema: "🌎️hub/💡️inference/🧬️schema/🔣️.json",
  twin: "🌎️hub/💡️inference/🧬️schema/🟦️.ts",
};
const texts = Object.fromEntries(await Promise.all(Object.entries(paths).map(async ([name, path]) => [name, await readFile(path, "utf8")])));
const frozen = JSON.parse(texts.frozen), ledger = JSON.parse(texts.ledger), wal = JSON.parse(texts.wal), approval = JSON.parse(texts.approval);
const bindingSource = await readFile("🌎️hub/🧪️tests/🌍️gis-map-fixtures/🟦️.ts", "utf8");
const digestMatch = bindingSource.match(/const digest = \(binding: unknown\): string =>[\s\S]*?\.digest\("hex"\);/);
if (!digestMatch) throw Error("frozen binding oracle changed");
const transpiler = new Bun.Transpiler({ loader: "ts" });
const bindingDigest = new Function("createHash", `${transpiler.transformSync(digestMatch[0])}\nreturn digest;`)(createHash);
const oracle = await readFile("🌎️hub/🧪️tests/💡️inference-fixtures/🟦️.ts", "utf8");
const start = oracle.indexOf("  const encoded: number[] = [];");
const end = oracle.indexOf("  if (canonical.toString(\"hex\")", start);
if (start < 0 || end < 0) throw Error("WAL canonical oracle changed");
const encode = new Function("fixture", `${transpiler.transformSync(oracle.slice(start, end))}\nreturn canonical;`);
const hash = text => createHash("sha256").update(text).digest("hex");
const old = { binding: frozen.expectedDigest, identity: ledger.identityDigest, job: ledger.outbox.jobId, proposal: ledger.outbox.proposalHash, mutation: ledger.outbox.mutationId, command: ledger.outbox.commandHex, commandHash: ledger.outbox.commandHash };
if (bindingDigest(frozen.binding) !== old.binding || ledger.identity.binding.digest !== old.binding || approval.binding.digest !== old.binding || frozen.binding.package.executionProtocol.appChannelVersion !== 26) throw Error("old binding authority differs");
if (hash(ledger.input) !== ledger.identity.inputHash || hash(`semio.hub.inference-job-id/v1\0${old.identity}`).slice(0, 32) !== old.job || hash(ledger.outbox.proposal) !== old.proposal || hash(`semio.hub.inference-approval-mutation/v1\0${old.job}\0${old.proposal}`).slice(0, 32) !== old.mutation || encode(wal).toString("hex") !== old.command || hash(Buffer.from(old.command, "hex")) !== old.commandHash || wal.encodedHex !== old.command || wal.jobId !== old.job || wal.proposalHash !== old.proposal) throw Error("old downstream authorities differ");
const revisedBinding = structuredClone(frozen.binding); revisedBinding.package.executionProtocol.appChannelVersion = 27;
const binding = bindingDigest(revisedBinding), identity = structuredClone(ledger.identity); identity.binding.digest = binding;
const identityDigest = hash(`semio.hub.inference-identity/v1\0${JSON.stringify(identity)}`);
const job = hash(`semio.hub.inference-job-id/v1\0${identityDigest}`).slice(0, 32);
const proposalText = ledger.outbox.proposal.split(old.job).join(job), proposal = hash(proposalText);
const mutation = hash(`semio.hub.inference-approval-mutation/v1\0${job}\0${proposal}`).slice(0, 32);
const newWal = structuredClone(wal); newWal.command.mutationId = mutation;
for (const name of ["diff", "inverse"]) {
  const original = Buffer.from(wal.command[name].payloadHex, "hex").toString("utf8");
  if (!original.includes(old.job)) throw Error(`WAL ${name} no longer contains its job`);
  newWal.command[name].payloadHex = Buffer.from(original.split(old.job).join(job)).toString("hex");
}
if (Buffer.from(newWal.command.diff.payloadHex, "hex").toString("utf8") !== proposalText) throw Error("diff differs from proposal");
const command = encode(newWal).toString("hex"), commandHash = hash(Buffer.from(command, "hex"));
const outputs = { ...texts };
function replace(name, before, after, required = true) { const count = outputs[name].split(before).length - 1; if (required && count === 0) throw Error(`missing ${name} reference`); outputs[name] = outputs[name].split(before).join(after); }
for (const name of ["ledger", "wal"]) replace(name, old.command, command);
for (const name of ["ledger", "wal"]) replace(name, old.commandHash, commandHash);
for (const name of ["wal"]) for (const field of ["diff", "inverse"]) replace(name, wal.command[field].payloadHex, newWal.command[field].payloadHex);
for (const name of ["ledger", "wal", "reconcile", "schema", "twin"]) replace(name, old.job, job);
for (const name of ["ledger", "wal"]) { replace(name, old.proposal, proposal); replace(name, old.mutation, mutation); }
for (const name of ["frozen", "ledger", "approval"]) replace(name, old.binding, binding);
replace("ledger", old.identity, identityDigest);
const version = /("appChannelVersion"\s*:\s*)26\b/g;
if ([...outputs.frozen.matchAll(version)].length !== 1) throw Error("frozen protocol inventory changed");
outputs.frozen = outputs.frozen.replace(version, (_, prefix) => `${prefix}27`);
const check = Object.fromEntries(["frozen", "ledger", "wal", "reconcile", "approval", "schema"].map(name => [name, JSON.parse(outputs[name])]));
if (bindingDigest(check.frozen.binding) !== check.frozen.expectedDigest || hash(`semio.hub.inference-identity/v1\0${JSON.stringify(check.ledger.identity)}`) !== check.ledger.identityDigest || encode(check.wal).toString("hex") !== check.wal.encodedHex || check.wal.encodedHex !== check.ledger.outbox.commandHex || check.wal.jobId !== check.ledger.outbox.jobId || hash(check.ledger.outbox.proposal) !== check.ledger.outbox.proposalHash || hash(Buffer.from(check.wal.encodedHex, "hex")) !== check.wal.commandHash) throw Error("regenerated GIS chain did not round-trip");
export const regeneratedFiles = Object.fromEntries(Object.entries(paths).map(([name, path]) => [path, { before: texts[name], after: outputs[name] }]));
console.log(`validated guarded neutral GIS regeneration across ${Object.keys(outputs).length} in-memory files; no files changed`);
