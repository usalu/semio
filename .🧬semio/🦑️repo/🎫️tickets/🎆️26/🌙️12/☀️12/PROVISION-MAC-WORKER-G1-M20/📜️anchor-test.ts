import { strict as assert } from "node:assert";
import cases from "./🔣️anchor-cases.json";
import { acceptsProtectedRootAnchorV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📤️publication/🌐️platform/🧮️read-plan/⚓️anchor/🟦️.ts";
for (const row of cases) assert.equal(acceptsProtectedRootAnchorV1(row.expected, row.actual, row.root), row.accepted, JSON.stringify(row));
console.log(`Checked ${cases.length} anchor cases`);
