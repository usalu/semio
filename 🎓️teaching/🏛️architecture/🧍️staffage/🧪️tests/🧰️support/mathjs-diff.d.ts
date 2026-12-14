import "mathjs";

/** ➖️ `diff` ships with mathjs 14 at runtime but its type package omits it: the successive differences of a number list, the one overload the foot-plant oracle uses. */
declare module "mathjs" {
  export function diff(values: readonly number[]): number[];
}
