import { parseHtmlNode } from "../📸️snapshot/🟦️.ts";
// 🌳 `HtmlSnapshot.root` is an `HtmlNode`, and `HtmlDiff`/`HtmlNodeDiff` diff that same node tree
// directly -- own types throughout (HTML is not XML; only the general "recursive node tree"
// *structural pattern* is borrowed from svg/xml, per the ticket brief).
import type { HtmlNode, RawTextKind } from '../📸️snapshot/🟦️.ts';
export type { HtmlNode, RawTextKind };

/** 🔺️ Diff for `stdio.html`. `doctype` is tri-state (`null` = cleared, absent = unchanged,
 * present = set). No `snapshot`-shaped full-replace field anywhere -- every diff is the
 * sparse field-by-field delta below. */
export interface HtmlDiff {
  doctype?: string | null;
  root?: HtmlNodeDiff;
}

/** 🌳 Recursive per-node diff, shaped like the `HtmlNode` it targets. */
export type HtmlNodeDiff =
  | { kind: 'element'; name?: string; attributes?: HtmlAttributesDiff; children?: HtmlChildrenDiff }
  | { kind: 'text'; text?: string }
  | { kind: 'comment'; text?: string }
  | { kind: 'rawText'; parentKind?: RawTextKind; text?: string }
  | { kind: 'replace'; node: HtmlNode };

/** 🏷️ Name-keyed, order-preserving attribute triple. */
export interface HtmlAttributesDiff {
  removed: string[];
  modified: HtmlAttrModified[];
  added: HtmlAttrAdded[];
}

export interface HtmlAttrModified {
  name: string;
  /** 🫥️ absent = unchanged, null = the attribute is now valueless, string = set. */
  value?: string | null;
}

export interface HtmlAttrAdded {
  index: number;
  name: string;
  value?: string | null;
}

/** 🌳 Index-keyed, recursive children triple. */
export interface HtmlChildrenDiff {
  removed: number[];
  modified: HtmlChildModified[];
  added: HtmlChildAdded[];
}

export interface HtmlChildModified {
  index: number;
  diff: HtmlNodeDiff;
}

export interface HtmlChildAdded {
  index: number;
  item: HtmlNode;
}

//#region 🚪️Parsers
/** 🚪️ Refusal of one instance position, the shape every `parse<Export>` below rejects with. */
export class stdioHtml5AnyDiffGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) {
    super(`${at}: ${why}`);
    this.at = at;
    this.why = why;
  }
}

const stdioHtml5AnyDiffGuardReject = (at: string, why: string): never => {
  throw new stdioHtml5AnyDiffGuardRefusal(at, why);
};

type stdioHtml5AnyDiffGuardTextBounds = { readonly minLength?: number; readonly maxLength?: number; readonly pattern?: string };
type stdioHtml5AnyDiffGuardRangeBounds = { readonly minimum?: number; readonly maximum?: number };
type stdioHtml5AnyDiffGuardSizeBounds = { readonly minItems?: number; readonly maxItems?: number };

export const stdioHtml5AnyDiffGuardObject = (value: unknown, at: string): Readonly<Record<string, unknown>> =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : stdioHtml5AnyDiffGuardReject(at, "value is not an object");
export const stdioHtml5AnyDiffGuardArray = (value: unknown, at: string, bounds: stdioHtml5AnyDiffGuardSizeBounds = {}): readonly unknown[] => {
  if (!Array.isArray(value)) return stdioHtml5AnyDiffGuardReject(at, "value is not an array");
  if (bounds.minItems !== undefined && value.length < bounds.minItems) stdioHtml5AnyDiffGuardReject(at, `array has fewer than ${bounds.minItems} items`);
  if (bounds.maxItems !== undefined && value.length > bounds.maxItems) stdioHtml5AnyDiffGuardReject(at, `array has more than ${bounds.maxItems} items`);
  return value;
};
export const stdioHtml5AnyDiffGuardString = (value: unknown, at: string, bounds: stdioHtml5AnyDiffGuardTextBounds = {}): string => {
  if (typeof value !== "string") return stdioHtml5AnyDiffGuardReject(at, "value is not a string");
  const length = [...value].length;
  if (bounds.minLength !== undefined && length < bounds.minLength) stdioHtml5AnyDiffGuardReject(at, `string is shorter than ${bounds.minLength}`);
  if (bounds.maxLength !== undefined && length > bounds.maxLength) stdioHtml5AnyDiffGuardReject(at, `string is longer than ${bounds.maxLength}`);
  if (bounds.pattern !== undefined && !new RegExp(bounds.pattern, "u").test(value)) stdioHtml5AnyDiffGuardReject(at, `string does not match ${bounds.pattern}`);
  return value;
};
export const stdioHtml5AnyDiffGuardBoolean = (value: unknown, at: string): boolean => (typeof value === "boolean" ? value : stdioHtml5AnyDiffGuardReject(at, "value is not a boolean"));
export const stdioHtml5AnyDiffGuardNumber = (value: unknown, at: string, bounds: stdioHtml5AnyDiffGuardRangeBounds = {}): number => {
  if (typeof value !== "number" || !Number.isFinite(value)) return stdioHtml5AnyDiffGuardReject(at, "value is not a finite number");
  if (bounds.minimum !== undefined && value < bounds.minimum) stdioHtml5AnyDiffGuardReject(at, `number is below ${bounds.minimum}`);
  if (bounds.maximum !== undefined && value > bounds.maximum) stdioHtml5AnyDiffGuardReject(at, `number is above ${bounds.maximum}`);
  return value;
};
export const stdioHtml5AnyDiffGuardInteger = (value: unknown, at: string, bounds: stdioHtml5AnyDiffGuardRangeBounds = {}): number =>
  Number.isSafeInteger(value) ? stdioHtml5AnyDiffGuardNumber(value, at, bounds) : stdioHtml5AnyDiffGuardReject(at, "value is not an integer");
export const stdioHtml5AnyDiffGuardMember = <T extends string>(value: unknown, at: string, members: readonly T[]): T =>
  members.includes(value as T) ? (value as T) : stdioHtml5AnyDiffGuardReject(at, `value is not one of ${members.join(", ")}`);
export const stdioHtml5AnyDiffGuardConstant = <T extends string | number | boolean>(value: unknown, at: string, expected: T): T =>
  value === expected ? expected : stdioHtml5AnyDiffGuardReject(at, `value is not ${String(expected)}`);
//#endregion 🚪️Parsers

export function parseHtmlDiff(value: unknown, at = "$"): HtmlDiff {
  const row = stdioHtml5AnyDiffGuardObject(value, at);
  return {
    doctype: row["doctype"] === undefined ? undefined : parseNullableString(row["doctype"], `${at}.doctype`),
    root: row["root"] === undefined ? undefined : parseHtmlNodeDiff(row["root"], `${at}.root`),
  };
}

export function parseHtmlAttrModified(value: unknown, at = "$"): HtmlAttrModified {
  const row = stdioHtml5AnyDiffGuardObject(value, at);
  return {
    name: stdioHtml5AnyDiffGuardString(row["name"], `${at}.name`),
    value: row["value"] === undefined ? undefined : parseNullableAttrValue(row["value"], `${at}.value`),
  };
}

export function parseHtmlAttrAdded(value: unknown, at = "$"): HtmlAttrAdded {
  const row = stdioHtml5AnyDiffGuardObject(value, at);
  return {
    index: stdioHtml5AnyDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    name: stdioHtml5AnyDiffGuardString(row["name"], `${at}.name`),
    value: row["value"] === undefined ? undefined : parseNullableAttrValue(row["value"], `${at}.value`),
  };
}

export function parseHtmlAttributesDiff(value: unknown, at = "$"): HtmlAttributesDiff {
  const row = stdioHtml5AnyDiffGuardObject(value, at);
  return {
    removed: stdioHtml5AnyDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => stdioHtml5AnyDiffGuardString(item, `${at}.removed[${index}]`)),
    modified: stdioHtml5AnyDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseHtmlAttrModified(item, `${at}.modified[${index}]`)),
    added: stdioHtml5AnyDiffGuardArray(row["added"], `${at}.added`).map((item, index) => parseHtmlAttrAdded(item, `${at}.added[${index}]`)),
  };
}

export function parseHtmlChildModified(value: unknown, at = "$"): HtmlChildModified {
  const row = stdioHtml5AnyDiffGuardObject(value, at);
  return {
    index: stdioHtml5AnyDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    diff: parseHtmlNodeDiff(row["diff"], `${at}.diff`),
  };
}

export function parseHtmlChildrenDiff(value: unknown, at = "$"): HtmlChildrenDiff {
  const row = stdioHtml5AnyDiffGuardObject(value, at);
  return {
    removed: stdioHtml5AnyDiffGuardArray(row["removed"], `${at}.removed`).map((item, index) => stdioHtml5AnyDiffGuardInteger(item, `${at}.removed[${index}]`, {"minimum": 0})),
    modified: stdioHtml5AnyDiffGuardArray(row["modified"], `${at}.modified`).map((item, index) => parseHtmlChildModified(item, `${at}.modified[${index}]`)),
    added: stdioHtml5AnyDiffGuardArray(row["added"], `${at}.added`).map((item, index) => parseHtmlChildAdded(item, `${at}.added[${index}]`)),
  };
}

export interface HtmlElementDiff {
  readonly name?: string;
  readonly attributes?: HtmlAttributesDiff;
  readonly children?: HtmlChildrenDiff;
}

export function parseHtmlElementDiff(value: unknown, at = "$"): HtmlElementDiff {
  const row = stdioHtml5AnyDiffGuardObject(value, at);
  return {
    name: row["name"] === undefined ? undefined : stdioHtml5AnyDiffGuardString(row["name"], `${at}.name`),
    attributes: row["attributes"] === undefined ? undefined : parseHtmlAttributesDiff(row["attributes"], `${at}.attributes`),
    children: row["children"] === undefined ? undefined : parseHtmlChildrenDiff(row["children"], `${at}.children`),
  };
}

export function parseHtmlChildAdded(value: unknown, at = "$"): HtmlChildAdded {
  const row = stdioHtml5AnyDiffGuardObject(value, at);
  return {
    index: stdioHtml5AnyDiffGuardInteger(row["index"], `${at}.index`, {"minimum": 0}),
    item: parseHtmlNode(row["item"], `${at}.item`),
  };
}

export function parseHtmlNodeDiff(value: unknown, at = "$"): HtmlNodeDiff {
  return ((row0) => { switch (stdioHtml5AnyDiffGuardMember(row0["kind"], `${at}.kind`, ["element", "text", "comment", "rawText", "replace"] as const)) { case "element": return { kind: "element", ...parseHtmlElementDiff(row0, `${at}`) }; case "text": return { kind: "text", text: row0["text"] === undefined ? undefined : stdioHtml5AnyDiffGuardString(row0["text"], `${at}.text`) }; case "comment": return { kind: "comment", text: row0["text"] === undefined ? undefined : stdioHtml5AnyDiffGuardString(row0["text"], `${at}.text`) }; case "rawText": return { kind: "rawText", parentKind: row0["parentKind"] === undefined ? undefined : stdioHtml5AnyDiffGuardMember(row0["parentKind"], `${at}.parentKind`, ["script", "style"] as const), text: row0["text"] === undefined ? undefined : stdioHtml5AnyDiffGuardString(row0["text"], `${at}.text`) }; case "replace": return { kind: "replace", node: parseHtmlNode(row0["node"], `${at}.node`) }; } })(stdioHtml5AnyDiffGuardObject(value, `${at}`));
}

export type NullableAttrValue = string | null;

export function parseNullableAttrValue(value: unknown, at = "$"): NullableAttrValue {
  return (value === null ? null : stdioHtml5AnyDiffGuardString(value, `${at}`));
}

export type NullableString = string | null;

export function parseNullableString(value: unknown, at = "$"): NullableString {
  return (value === null ? null : stdioHtml5AnyDiffGuardString(value, `${at}`));
}
