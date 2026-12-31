import { parseServiceSession, type ServiceSession } from "../../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🧾️session/🟦️.ts";
import schema from "./🔣️.json" with { type: "json" };

export type WgpuResponseRowV1 = Readonly<{ route: string; sha256: string }>;
export type WgpuResponseReceiptV1 = Readonly<{ schema: "semio.wgpu.response-receipt/v1"; session: ServiceSession; variant: string; profile: "prototype" | "release"; rows: readonly WgpuResponseRowV1[] }>;
export type WgpuResponseReceiptIdentityV1 = Readonly<{ session: ServiceSession; variant: string; profile: "prototype" | "release" }>;

const RECEIPT_SCHEMA: WgpuResponseReceiptV1["schema"] = "semio.wgpu.response-receipt/v1";
if (schema.properties.schema.const !== RECEIPT_SCHEMA) throw Error("WGPU receipt schema mismatch");

const keys = (value: unknown, names: string): value is Record<string, unknown> => value !== null && typeof value === "object" && !Array.isArray(value) && Object.keys(value).sort().join(",") === names;
const variantPattern = new RegExp(schema.properties.variant.pattern);
const hashPattern = new RegExp(schema.$defs.Row.properties.sha256.pattern);
const routeLimit = schema.$defs.Row.properties.route.maxLength;
const rowLimit = schema.properties.rows.maxItems;

function routeV1(route: unknown): route is string {
 if (typeof route !== "string" || route.length < 2 || route.length > routeLimit || !route.startsWith("/") || route.startsWith("//")) return false;
 try {
  const segments = route.slice(1).split("/");
  return segments.every(segment => {
   const decoded = decodeURIComponent(segment);
   return decoded !== "" && decoded !== "." && decoded !== ".." && !/[\/\\\u0000-\u001f\u007f]/u.test(decoded) && encodeURIComponent(decoded) === segment;
  });
 } catch { return false; }
}

/** 🧾️ Makes a deterministic bounded route receipt from an independently held Vite session and raw response digests. */
export function createWgpuResponseReceiptV1(session: ServiceSession, variant: string, profile: "prototype" | "release", rows: readonly WgpuResponseRowV1[]): WgpuResponseReceiptV1 {
 const parsed = parseServiceSession(session);
 if (typeof variant !== "string" || !variantPattern.test(variant) || (profile !== "prototype" && profile !== "release") || !Array.isArray(rows) || rows.length < 1 || rows.length > rowLimit) throw Error("Invalid WGPU receipt identity or roster");
 const ordered = rows.map(row => {
  if (!keys(row, "route,sha256") || !routeV1(row.route) || typeof row.sha256 !== "string" || !hashPattern.test(row.sha256)) throw Error("Invalid WGPU receipt row");
  return Object.freeze({ route: row.route, sha256: row.sha256 });
 }).sort((a,b) => a.route < b.route ? -1 : a.route > b.route ? 1 : 0);
 if (ordered.some((row,index) => index > 0 && row.route === ordered[index-1]!.route)) throw Error("Duplicate WGPU receipt route");
 return Object.freeze({ schema: RECEIPT_SCHEMA, session: Object.freeze({ ...parsed }), variant, profile, rows: Object.freeze(ordered) });
}

/** 🔎️ Reads only a canonical receipt for the exact independently held session and selected WGPU identity. */
export function readWgpuResponseReceiptV1(value: unknown, expected: WgpuResponseReceiptIdentityV1): WgpuResponseReceiptV1 {
 if (!keys(value, "profile,rows,schema,session,variant") || value.schema !== schema.properties.schema.const) throw Error("Invalid WGPU response receipt");
 const session = parseServiceSession(value.session), wanted = parseServiceSession(expected.session);
 if (session.id !== wanted.id || session.owner !== wanted.owner || session.pid !== wanted.pid || session.schema !== wanted.schema || value.variant !== expected.variant || value.profile !== expected.profile) throw Error("WGPU receipt identity changed");
 const receipt = createWgpuResponseReceiptV1(session, value.variant as string, value.profile as "prototype" | "release", value.rows as WgpuResponseRowV1[]);
 if ((value.rows as WgpuResponseRowV1[]).some((row,index) => row.route !== receipt.rows[index]!.route)) throw Error("Noncanonical WGPU receipt order");
 return receipt;
}
