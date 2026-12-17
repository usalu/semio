import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import unique from "lodash/uniq.js";
const fixture = await Bun.file(join(dirname(fileURLToPath(import.meta.url)), "activation-custody-law.json")).json();
function retire(order) {
 const members = new Set(["resident", "borrower1", "borrower2"]);
 let live = true;
 const release = [];
 for (const member of order) {
  if (!members.delete(member)) throw new Error("duplicate owner");
  if (member === "resident") live = false;
  if (!members.size) release.push(member);
 }
 return { live, release: unique(release) };
}
const first = retire(["resident", "borrower1", "borrower2"]);
const second = retire(["borrower1", "borrower2", "resident"]);
if (first.live !== fixture.resident_first.live_after_owner_close || JSON.stringify(first.release) !== JSON.stringify(fixture.resident_first.release_at) || JSON.stringify(second.release) !== JSON.stringify(fixture.borrowers_first.release_at)) throw new Error("activation custody oracle mismatch");
console.log("activation custody third-party oracle passed");
