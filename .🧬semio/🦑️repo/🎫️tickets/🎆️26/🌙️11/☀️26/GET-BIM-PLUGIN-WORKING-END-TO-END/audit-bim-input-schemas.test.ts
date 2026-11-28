import { expect, test } from "bun:test";
import { readdirSync, readFileSync, writeFileSync, existsSync } from "node:fs";
import { join } from "node:path";
import { mutationInputAudit } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🛂️manifest/📥️mutation-input-schema/🟦️.ts";

const any = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema";
const artifact = JSON.parse(readFileSync(join(any, "🔣️.json"), "utf8"));
const resolver = (id: string): unknown => (id === artifact.$id ? artifact : undefined);
const root = join(any, "🧬️mutations");

test("every bim leaf payload schema reads without findings", () => {
  const rows: string[] = [];
  let leaves = 0;
  for (const dir of readdirSync(root).sort()) {
    const file = join(root, dir, "🧬️schema", "🔣️.json");
    if (!existsSync(file)) continue;
    leaves += 1;
    const audit = mutationInputAudit(readFileSync(file, "utf8"), resolver);
    for (const finding of audit.findings) rows.push(`${dir}\t${finding.code}\t${finding.pointer}\t${finding.message}`);
  }
  writeFileSync(join(import.meta.dir, "🗑️generated", "bim-input-findings.tsv"), rows.join("\n"));
  console.log(`leaves ${leaves} findings ${rows.length}`);
  expect(rows.length).toBe(0);
});
