import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import some from "lodash/some";
import every from "lodash/every";

test("the shared refresh admission cases agree with a separate queue oracle", () => {
  const rows = readFileSync(new URL("./🔣️.csv", import.meta.url), "utf8").trim().split(/\r?\n/).slice(1);
  for (const line of rows) {
    const [pending, capacity, queued, admitted, remaining, output] = line.split(",");
    const queue = queued === "empty" ? [] : [queued];
    const canAdmit = pending !== "true" || some(queue, value => value === "full") || queue.length < Number(capacity);
    const result = pending === "true" && canAdmit && !some(queue, value => value === "full") ? [...queue, "full"] : queue;
    expect(canAdmit).toBe(admitted === "true");
    expect(pending === "true" && !canAdmit).toBe(remaining === "true");
    expect(result[0] ?? "empty").toBe(output);
  }
});

test("the shared preparation cases retry only a fundable demand", () => {
  const rows = readFileSync(new URL("./📏️retry.csv", import.meta.url), "utf8").trim().split(/\r?\n/).slice(1);
  for (const line of rows) {
    const [demand, items, copy, depth, ceilingItems, ceilingCopy, ceilingDepth, result] = line.split(",");
    const funds = (values: string[]) => every(values, (value, index) => Number(value) >= [1, 100, 1][index]);
    const actual = demand === "none" || funds([items, copy, depth]) ? "idle" : funds([ceilingItems, ceilingCopy, ceilingDepth]) ? "retry" : "fault";
    expect(actual).toBe(result);
  }
});


test("the shared scoped refresh cases agree with a separate queue oracle", () => {
  const rows = readFileSync(new URL("./📌️scoped.csv", import.meta.url), "utf8").trim().split(/\r?\n/).slice(1);
  for (const line of rows) {
    const [pending, cancelled, capacity, queued, admitted, acknowledged, output] = line.split(",");
    const queue = queued === "empty" ? [] : [queued];
    const covered = some(queue, value => value === "full" || value === "panel");
    const ready = pending === "true" && cancelled !== "true" && (covered || queue.length < Number(capacity));
    const after = ready && !covered ? [...queue, "panel"] : queue;
    expect(pending !== "true" || ready).toBe(admitted === "true");
    expect(ready).toBe(acknowledged === "true");
    expect(after[0] ?? "empty").toBe(output);
  }
});
