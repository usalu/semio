import { readFileSync, writeFileSync } from "node:fs";

const root = "🧰️framework/🔨️modules/🏃️process";
const warden = root + "/🏗️build/🌡️host-capacity/🛡️warden";
const growth = root + "/📦️artifacts/🏗️native-build/🎟️admission";
const handoff = warden + "/🧪️tests/🛡️grant-covers-life";
const retry = growth + "/🧪️tests/🔁️overhead-livelock";
const edits = new Map();

function change(path, before, after) {
  const text = edits.get(path) ?? readFileSync(path, "utf8");
  if (text.split(before).length !== 2) throw new Error("Source or fixture changed: " + path);
  edits.set(path, text.replace(before, after));
}

function addVector(path, list, baseline, vector) {
  const data = JSON.parse(readFileSync(path, "utf8"));
  const original = data[list].find(row => row.name === baseline);
  if (!original || data[list].some(row => row.name === vector.name)) throw new Error("Unexpected vectors: " + path);
  data[list].push({ ...original, ...vector });
  edits.set(path, JSON.stringify(data, null, 2) + "\n");
}

change(warden + "/🟦️.ts",
  'import { refuseProcessV1 } from "../../../📖️texts/🟦️.ts";',
  'import { refuseProcessV1 } from "../../../📖️texts/🟦️.ts";\nimport type { ProcessStartReadV1 } from "../../../🔖️identity/🟦️.ts";');
change(warden + "/🟦️.ts",
  ' processStart: (pid: number) => number | "unknown" | null | undefined,',
  ' processStart: (pid: number) => ProcessStartReadV1 | undefined,');
change(handoff + "/🟦️.ts",
  "pid=>starts.get(pid),waiters)",
  'pid=>pid===child.pid && "childGone" in vector && vector.childGone ? "gone" : starts.get(pid),waiters)');
addVector(handoff + "/handoff.json", "cases", "child birth changed", { name: "child disappeared", childGone: true });

change(growth + "/🟦️.ts",
  "const room = host === undefined ? undefined : host.availableMegabytes - host.floorMegabytes - host.interactiveReserveMegabytes;",
  "const room = host?.availableMegabytes === undefined ? undefined : host.availableMegabytes - host.floorMegabytes - host.interactiveReserveMegabytes;");
change(retry + "/🟦️.ts",
  "local:()=>({...local,availableMegabytes:2100}),fleet:()=>[],acquire:async ask",
  'local:()=>"unknownAvailability" in row && row.unknownAvailability ? local : {...local,availableMegabytes:2100},fleet:()=>[],acquire:async ask');
addVector(retry + "/🔣️.json", "retryCases", "unchanged", { name: "unchanged with unknown host availability", unknownAvailability: true });

if (process.argv.includes("--apply")) for (const [file, text] of edits) writeFileSync(file, text);
console.log(process.argv.includes("--apply") ? "Applied" : "Verified without writes", [...edits.keys()]);
