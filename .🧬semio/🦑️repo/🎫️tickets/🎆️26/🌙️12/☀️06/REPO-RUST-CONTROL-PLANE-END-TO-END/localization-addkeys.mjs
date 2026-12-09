import { readFileSync, writeFileSync } from "node:fs";
const [file, rows] = process.argv.slice(2);
const doc = JSON.parse(readFileSync(file, "utf8"));
for (const [key, leaf] of Object.entries(JSON.parse(rows))) doc.messages[key] = leaf;
writeFileSync(file, JSON.stringify(doc, null, 2) + "\n");
