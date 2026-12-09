import { readFileSync } from "node:fs";

export type ActorSchemaTableV1 = { version: 1; header: string; types: { name: string; version: number; typescript: string }[] };

/** 🔍️ Rejects unversioned, duplicate, or name-mismatched schema rows before rendering. */
export function validateActorSchemaV1(table: ActorSchemaTableV1): void {
  const names = new Set<string>();
  for (const { name, version, typescript } of table.types) {
    if (!Number.isInteger(version) || version < 1) throw new Error(`schema \`${name}\` has no positive version`);
    if (names.has(name)) throw new Error(`duplicate schema \`${name}\``);
    names.add(name);
    if (!typescript.startsWith(`export type ${name} = `)) throw new Error(`schema \`${name}\` declaration has a mismatched name`);
  }
}

/** 🖨️ Renders the header and every declaration of the versioned wire schema table, each followed by a blank line. */
export function renderActorSchemaV1(table: ActorSchemaTableV1): string {
  validateActorSchemaV1(table);
  return table.header + table.types.map(({ typescript }) => `${typescript}\n\n`).join("");
}

/** 🟦️ Renders the actor TypeScript mirror from the schema table owned beside this renderer. */
export function renderActorTypegenV1(): string {
  return renderActorSchemaV1(JSON.parse(readFileSync(new URL("../🧬️schema/🔣️.json", import.meta.url), "utf8")) as ActorSchemaTableV1);
}
