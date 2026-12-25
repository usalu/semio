/** 🎞️ The portable rule and the parameter bindings used to execute it. */
import {parseRule,type Rule,type PropertyValue} from "../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🟦️.ts";

export const REWRITE_MEDIA_SCHEMA="trinity.rewrite.invocation";
export const REWRITE_MEDIA_MAX_BYTES=64*1024;
export interface RewriteInvocation{rule:Rule;bindings:Record<string,PropertyValue>}
/** 💎️ The media value carries parameter values as plain intrinsic JSON. */
const intrinsic=(value:unknown):PropertyValue=>value as PropertyValue;
/** 📥️ Decodes the closed invocation record. */
export function parseRewriteInvocation(value:unknown):RewriteInvocation{if(!value||typeof value!=="object"||Array.isArray(value)||Object.keys(value).sort().join()!=="bindings,rule")throw Error("rewrite invocation requires exactly rule and bindings");const row=value as{rule:unknown;bindings:unknown};if(!row.bindings||typeof row.bindings!=="object"||Array.isArray(row.bindings))throw Error("rewrite bindings object required");return{rule:parseRule(row.rule,intrinsic),bindings:row.bindings as Record<string,PropertyValue>};}
