import { readFileSync } from "node:fs";

export type UiContractSchemaTableV1 = { version: 1; header: string; types: { name: string; version: number; typescript: string }[] };

/** 🔍️ Rejects unversioned, duplicate, or name-mismatched schema rows before rendering. */
export function validateUiContractSchemaV1(table: UiContractSchemaTableV1): void {
  const names = new Set<string>();
  for (const { name, version, typescript } of table.types) {
    if (!Number.isInteger(version) || version < 1) throw new Error(`schema \`${name}\` has no positive version`);
    if (names.has(name)) throw new Error(`duplicate schema \`${name}\``);
    names.add(name);
    if (!typescript.includes(`export type ${name}`) && !typescript.includes(`export interface ${name}`)) throw new Error(`schema \`${name}\` declaration has a mismatched name`);
  }
}

/** 🖨️ Renders the header, then every declaration separated by one blank line and ended by one newline. */
export function renderUiContractSchemaV1(table: UiContractSchemaTableV1): string {
  validateUiContractSchemaV1(table);
  return `${table.header}${table.types.map(({ typescript }) => typescript).join("\n\n")}\n`;
}

/** 🟦️ Renders the semantic UI TypeScript mirror from the schema table owned beside this renderer. */
export function renderUiContractTypegenV1(): string {
  return renderUiContractSchemaV1(JSON.parse(readFileSync(new URL("../🧬️schema/🔣️.json", import.meta.url), "utf8")) as UiContractSchemaTableV1);
}
