import { expect, test } from "bun:test";
import { readLockHandoff } from "./queued-lock-handoff.ts";
import vectors from "./queued-lock-handoff-vectors.json" with { type: "json" };

for (const { changes, valid } of vectors.cases) {
  test("validates handoff " + JSON.stringify(changes), () => {
    const marker = { ...vectors.default, ...changes };
    const parse = () => readLockHandoff(JSON.stringify(marker), vectors.token);
    if (valid) expect(parse()).toEqual(marker);
    else expect(parse).toThrow();
  });
}
