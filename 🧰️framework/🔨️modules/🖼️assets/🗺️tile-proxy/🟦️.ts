import schema from "./🧬️schema/🔣️.json" with { type: "json" };

/** ⏱️ Finite transport budgets authored with the neutral portable asset contract. */
export const TILE_PROXY_TRANSPORT_LIMITS_V1 = Object.freeze({ ...schema.definitions.TileProxyTransportLimitsV1.default });

const directTileTemplate = new RegExp(schema.definitions.DirectTileTemplateV1.pattern, "u");

/** 🧩️ Whether `value` is a bounded https tile URL template with `{z}`, `{x}` and `{y}`, safe to request from a visitor's browser. */
export function isDirectTileTemplateV1(value: unknown): value is string {
  return typeof value === "string" && value.length <= schema.definitions.DirectTileTemplateV1.maxLength && directTileTemplate.test(value);
}

/** 🗂️ One owner-authored upstream and workspace cache route. `maxZoom` is the deepest level the upstream serves; `staticDelivery: "direct"` marks
 * an upstream whose tiles a static build must not copy, so the published site requests them from the visitor's browser; such an upstream is a
 * tile URL template or a TileJSON endpoint the browser resolves. */
export type TileProxyAssetSpecV1 = { readonly kind: "tile-proxy"; readonly route: string; readonly upstream: string; readonly cache: string; readonly userAgent: string; readonly maxZoom?: number; readonly staticDelivery?: "copy" | "direct" };

type TileProxyFieldRule = { readonly type?: string; readonly const?: string; readonly enum?: readonly string[]; readonly minimum?: number; readonly maximum?: number; readonly minLength?: number; readonly maxLength?: number; readonly pattern?: string };

function tileProxyFieldAdmitted(rule: TileProxyFieldRule, field: unknown): boolean {
  if (rule.type === "integer") return Number.isInteger(field) && (field as number) >= rule.minimum! && (field as number) <= rule.maximum!;
  if (typeof field !== "string" || field.normalize("NFC") !== field) return false;
  return (rule.const === undefined || field === rule.const) && (rule.enum === undefined || rule.enum.includes(field)) && (rule.minLength === undefined || Array.from(field).length >= rule.minLength) && (rule.maxLength === undefined || Array.from(field).length <= rule.maxLength) && (rule.pattern === undefined || new RegExp(rule.pattern, "u").test(field));
}

/** 🛂️ Admits only the exact fields and bounds authored in the portable asset schema. */
export function parseTileProxyAssetSpecV1(value: unknown): TileProxyAssetSpecV1 {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw Error("tile asset must be a record");
  const record = value as Record<string, unknown>;
  if (Object.keys(record).some(key => !Object.hasOwn(schema.properties, key)) || schema.required.some(key => !Object.hasOwn(record, key))) throw Error("tile asset fields differ from its schema");
  const conditional = Object.entries(schema.if.properties).every(([key, rule]) => record[key] === rule.const) ? Object.entries(schema.then.properties) : [];
  for (const [key, rule] of [...Object.entries(schema.properties), ...conditional]) {
    if (Object.hasOwn(record, key) && !tileProxyFieldAdmitted(rule as TileProxyFieldRule, record[key])) throw Error(`invalid tile asset ${key}`);
  }
  return record as TileProxyAssetSpecV1;
}
