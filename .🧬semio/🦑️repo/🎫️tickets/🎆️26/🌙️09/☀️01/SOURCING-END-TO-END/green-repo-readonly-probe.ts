import { homedir } from "node:os";
import { join } from "node:path";

const root = process.cwd(), base = "🧰️framework/🛍️products/🦑️repo/🔨️modules";
const { fleetFetchContextV1 } = await import(join(root, base, "📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts"));
const { greenTripleV1, greenReceiptsV1, greenSelectV1, greenPayloadPresentV1 } = await import(join(root, base, "📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts"));
const { greenContractsV1 } = await import(join(root, base, "📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts"));
const { greenInstalledV1 } = await import(join(root, base, "💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts"));
const context = fleetFetchContextV1(process.env, root), triple = greenTripleV1(), storeRoot = context.storeRoot, contracts = greenContractsV1(root);
if (!triple || !storeRoot || !contracts) throw new Error("Host, fleet store, and current contracts are required");
const receipts = greenReceiptsV1(storeRoot, triple), installed = greenInstalledV1(homedir()), decision = greenSelectV1({receipts, triple, ...(installed ? {installedBinary: installed.binary} : {}), need:{contracts}, nowMs: Date.now()});
const candidates = await Promise.all(receipts.filter((row: {binary:{sha256:string}}) => decision.order.includes(row.binary.sha256)).map(async (row: {generation:string; sourceClosure:string; binary:{sha256:string}; publishedAtMs:number}) => ({generation:row.generation, sourceClosure:row.sourceClosure, binarySha256:row.binary.sha256, publishedAtMs:row.publishedAtMs, payloadManifestPresent:await greenPayloadPresentV1(context,row)})));
console.log(JSON.stringify({triple, totalReceipts:receipts.length, installed:installed ?? null, decision, candidates}));
