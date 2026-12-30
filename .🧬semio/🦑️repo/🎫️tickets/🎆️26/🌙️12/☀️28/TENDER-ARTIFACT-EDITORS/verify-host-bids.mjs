import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
const local = path => import(pathToFileURL(process.cwd() + "/" + path));
const {verifyBid} = await local("bid-exchange.ts");
const {withoutPricing} = await local("pdf-bills.ts");
const {document: doc} = JSON.parse(readFileSync("🧪️tests/position-vat.json"));
for (const name of ["bid.x84", "bid.onlv"]) {
  const bytes = new Uint8Array(readFileSync(new URL("./🗑️generated/profile-output/" + name, import.meta.url)));
  const bid = await verifyBid(withoutPricing(doc), {name, bytes});
  assert.deepEqual(bid.doc,doc);
  assert.equal(bid.bidder,"Alpine");
  console.log(name,bid.grossCents);
}
