/** 🗜️ Subject adapter of the schema-layout case: the canonical layout of the twin-projection model answers every committed vector and every generated document, and is held to the independent Python json writer and DeepDiff.
 * @see ./🥒️.feature
 * @see ./🐍️.py
 * @see ../../🧩️model/🟦️.ts
 */
import { createHash } from "node:crypto";
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { SCHEMA_INDENT_LINES, serializeSchema } from "../../🧩️model/🟦️.ts";

const VECTORS = "shared://🗜️schema-layout/🔣️.json";

type Node = Record<string, unknown>;
type Vectors = { readonly limitLines: number; readonly cases: readonly { readonly id: string; readonly original: string; readonly document: Node; readonly expected: string; readonly layout: "indent" | "compact" }[] };

const vectors = (ctx: AdapterContext): Vectors => JSON.parse(new TextDecoder().decode(ctx.inputBytes(VECTORS))) as Vectors;
const digest = (text: string): string => createHash("sha256").update(text).digest("hex");
const generated = (title: string, count: number): Node => ({ $schema: "http://json-schema.org/draft-07/schema#", title, type: "object", properties: Object.fromEntries(Array.from({ length: count }, (_, at) => [`p${at}`, { type: "number" }])) });
const large = (): Node => generated("Large", SCHEMA_INDENT_LINES);
const edge = (): Node => generated("Edge", Math.floor((SCHEMA_INDENT_LINES - 8) / 4));
const indented = (document: Node): string => `${JSON.stringify(document, null, 2)}\n`;

function summary(text: string, document: Node, original: string): unknown {
  const again = serializeSchema(JSON.parse(text) as Node, text);
  return { lines: text.split("\n").length, sha256: digest(text), valueEqual: JSON.stringify(JSON.parse(text)) === JSON.stringify(document), stable: again === text, original: original === text };
}

function rows(ctx: AdapterContext, layout: "indent" | "compact"): unknown {
  return Object.fromEntries(vectors(ctx).cases.filter((row) => row.layout === layout).map((row) => {
    const text = serializeSchema(row.document, row.original);
    return [row.id, { text, matchesExpected: text === row.expected, ...(summary(text, row.document, row.original) as object) }];
  }));
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "short-document-is-indented": { subject: (ctx) => ({ projection: rows(ctx, "indent") }) },
    "long-document-is-compact": { subject: () => { const document = large(), original = indented(document), text = serializeSchema(document, original); return { projection: { text: summary(text, document, original) } }; } },
    "compact-original-stays-compact": { subject: (ctx) => ({ projection: rows(ctx, "compact") }) },
    "document-at-the-limit-stays-indented": { subject: () => { const document = edge(), original = indented(document), text = serializeSchema(document, original); return { projection: { text: summary(text, document, original), indentedLines: original.split("\n").length } }; } },
    "rendering-is-idempotent": {
      subject: (ctx) => ({ projection: Object.fromEntries([...vectors(ctx).cases.map((row) => [row.id, row.expected] as const), ["large", serializeSchema(large(), indented(large()))] as const, ["edge", serializeSchema(edge(), indented(edge()))] as const].map(([id, text]) => [id, serializeSchema(JSON.parse(text) as Node, text) === text])) }),
    },
    "limit-is-the-limit-of-the-model": { subject: (ctx) => ({ projection: { limitLines: vectors(ctx).limitLines, model: SCHEMA_INDENT_LINES } }) },
  },
});
