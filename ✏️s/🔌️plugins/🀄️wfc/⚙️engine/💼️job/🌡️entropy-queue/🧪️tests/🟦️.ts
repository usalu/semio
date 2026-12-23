/** 🔮️ Independent oracle of the entropy queue fixture: a plain map searched linearly. */
import { describe, expect, test } from "bun:test";
import fixture from "./🔣️.json";

//#region 🔮️Oracle
function replay(operations: (string | number | null)[][]): (number | null)[] {
  const keys = new Map<number, number>();
  return operations.flatMap(([name, node, key]) => {
    if (name === "set") keys.set(node as number, key as number);
    if (name === "remove") keys.delete(node as number);
    if (name !== "pop") return [];
    const head = [...keys].sort((a, b) => a[1] - b[1] || a[0] - b[0])[0]?.[0] ?? null;
    if (head !== null) keys.delete(head);
    return [head];
  });
}
//#endregion 🔮️Oracle

//#region 🧪️Cases
describe("wfc engine entropy queue fixture", () => {
  for (const { id, operations } of fixture.cases) {
    test(id, () => {
      expect(replay(operations)).toEqual(operations.filter(operation => operation[0] === "pop").map(operation => operation[1] as number | null));
    });
  }
});
//#endregion 🧪️Cases
