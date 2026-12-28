/** 🧹️ One dispatch for a drag across several rows' toggle actions, the same rule the wgpu renderer applies.
 * @see ./🧬️schema/🔣️.json */

import type { UiValue } from "@semio-tech/framework-manifest/ui-contract-and-canvas-types";

const isObject = (value: unknown): value is Record<string, unknown> => value !== null && typeof value === "object" && !Array.isArray(value);
const same = (left: unknown, right: unknown): boolean => Array.isArray(left) && Array.isArray(right)
  ? left.length === right.length && left.every((item, index) => same(item, right[index]))
  : isObject(left) && isObject(right)
    ? Object.keys(left).length === Object.keys(right).length && Object.keys(left).every((key) => key in right && same(left[key], right[key]))
    : Object.is(left, right);

/** 🧹️ Joins the argument objects of the swept row targets: lists are concatenated without repeats, every other member must
 * be equal in all of them. `null` when there is no row or the rows cannot be one dispatch. */
export function mergeSweptArgs(rows: readonly (UiValue | undefined)[]): Record<string, UiValue> | null {
  if (rows.length === 0 || !rows.every(isObject)) return null;
  const members = rows as readonly Record<string, UiValue>[], keys = Object.keys(members[0]!);
  if (members.some((row) => Object.keys(row).length !== keys.length || keys.some((key) => !(key in row)))) return null;
  const merged: Record<string, UiValue> = {};
  for (const key of keys) {
    const values = members.map((row) => row[key]);
    if (Array.isArray(values[0])) {
      if (!values.every(Array.isArray)) return null;
      merged[key] = values.flat().filter((item, index, all) => all.findIndex((other) => same(other, item)) === index);
    } else if (values.every((value) => same(value, values[0]))) merged[key] = values[0];
    else return null;
  }
  return merged;
}
