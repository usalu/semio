/** 🧭️ Replays the shared picker cases directly when the managed test runner cannot acquire its snapshot. */
import { deepStrictEqual } from "node:assert/strict";
import { strToU8, zipSync } from "fflate";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🗜️package-routing/🧫️fixtures/🔣️.json";
import { inspectPackageV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🗜️package-sniff/🟦️.ts";
import { routePickedFileV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📂️picked-file-opening/🟦️.ts";

const claim = fixture.claim;
const catalog = {
  descriptors: () => [{ kindId: "s.stdio.xlsx", shortId: "xlsx", aliases: [], mimes: [], extensions: [".xlsx"] }],
  artifactRefOf: () => "s.stdio.xlsx@ecma-376/*",
  packageOf: () => claim,
};
const signal = new AbortController().signal;

for (const level of [0, 9] as const) {
  for (const row of fixture.cases) {
    const entries = Object.fromEntries(Object.entries(row.entries ?? {}).map(([name, text]) => [name, strToU8(row.padPart?.path === name ? `${text}<!-- ${"x".repeat(row.padPart.bytes)} -->` : text)]));
    const archive = row.raw === undefined ? zipSync(entries, { level }) : Uint8Array.from(Array.from(row.raw, (character) => character.charCodeAt(0)));
    const bytes = row.cutTail === undefined ? archive : archive.slice(0, -row.cutTail);
    const source = { size: bytes.length, read: async (start: number, end: number) => bytes.slice(start, end) };
    deepStrictEqual(await inspectPackageV1(source, claim, signal), row.verdict, row.id);
    const route = await routePickedFileV1(catalog, { name: "Workbook.XLSX" }, async () => bytes, { source, signal });
    if (row.verdict.kind === "match") {
      deepStrictEqual(route.kind === "routed" && route.artifactRef, row.verdict.artifactRef ?? catalog.artifactRefOf(), row.id);
    } else {
      deepStrictEqual(route, { kind: "refused", reason: "content-mismatch" }, row.id);
    }
  }
}
console.log(`${fixture.cases.length * 2} package inspections and file routes passed`);
