import { expect, test } from "bun:test";
import cases from "./🔣️retired.json";
import { createRetiredRequests } from "../retired.ts";

test("only previously owned request IDs retire", () => {
  for (const row of cases) {
    const retired = createRetiredRequests();
    for (const id of row.retired) retired.retire(BigInt(id));
    for (const response of row.responses) expect(retired.has(BigInt(response.id))).toBe(response.accepted);
  }
});
