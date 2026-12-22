import { greenReceiptsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts";
import { greenContractsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts";

const current = greenContractsV1(process.cwd());
if (!current) throw Error("The live contract is unreadable");
const receipts = greenReceiptsV1("/Volumes/semio-store", "darwin-arm64");
for (const receipt of receipts.filter(row => row.publisher === "g1-server").slice(0, 4)) {
 const paths = new Set([...Object.keys(current), ...Object.keys(receipt.contracts)]);
 const differences = [...paths].filter(path => current[path] !== receipt.contracts[path]);
 console.log(JSON.stringify({ generation: receipt.generation, differences, publishedAt: new Date(receipt.publishedAtMs).toISOString() }));
}
