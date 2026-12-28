import { existsSync, statSync } from "node:fs";
import { releaseLicencesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🏷️release/🟦️.ts";

const licences = await releaseLicencesV1(process.cwd(), "draw");
const bytes = licences.reduce((count, row) => {
  if (!existsSync(row.file)) throw new Error("Missing notice: " + row.title);
  return count + statSync(row.file).size;
}, 0);
console.log(JSON.stringify({ notices: licences.length, bytes }));
