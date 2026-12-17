import { expect, test } from "bun:test";
import { componentEmbed, componentNew } from "@bytecodealliance/jco-transpile/wasm-tools";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import cases from "./🔣️.json" with { type: "json" };
import { BLOB_CUSTODY_PAGE_BYTES } from "../🟦️.ts";

test("bounded blob custody neutral fixtures satisfy the independent JSON Schema oracle", () => {
  const validate = new Ajv2020({ strict: true }).compile(schema);
  for (const row of cases) expect(validate(row.value), row.name).toBe(row.valid);
  const lease = "a".repeat(64);
  expect(validate({ kind: "write", lease, offset: 0, limit: BLOB_CUSTODY_PAGE_BYTES })).toBe(true);
  expect(validate({ kind: "write", lease, offset: 0, limit: BLOB_CUSTODY_PAGE_BYTES + 1 })).toBe(false);
  expect(validate({ kind: "page", offset: 0, end: false, bytes: Array(BLOB_CUSTODY_PAGE_BYTES + 1).fill(0) })).toBe(false);
});

test("WIT custody variants cover every neutral schema message", async () => {
  const wit = await Bun.file(new URL("../../📜️blob-custody.wit", import.meta.url)).text();
  const witSource = wit + "\nworld custody-proof { import blob-custody; }\n";
  const core = await componentEmbed({ witSource, world: "custody-proof", dummy: true });
  const component = await componentNew(core, []);
  expect([...component.subarray(0, 4)]).toEqual([0, 97, 115, 109]);
  for (const kind of ["request", "response"] as const) {
    const variants = wit.match(new RegExp("variant " + kind + " \\{([\\s\\S]*?)\\}"))?.[1];
    expect(variants).toBeDefined();
    const actual = [...variants!.matchAll(/^\s*([a-z-]+)(?:\([^)]*\))?,/gm)].map((match) => match[1]).sort();
    const rules = schema.$defs[kind].oneOf as unknown as Array<{ properties: { kind: { const?: string; enum?: string[] } } }>;
    const expected = rules.flatMap(({ properties: { kind } }) => kind.const ? [kind.const] : kind.enum ?? []).sort();
    expect(actual).toEqual(expected);
  }
});
