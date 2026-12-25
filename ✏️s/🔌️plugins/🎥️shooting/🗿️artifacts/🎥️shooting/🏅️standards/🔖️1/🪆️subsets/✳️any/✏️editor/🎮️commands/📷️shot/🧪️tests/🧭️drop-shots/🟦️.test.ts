/** 🧲️ The shot drop order of the shared fixture, restated with plain array splicing. */
import { expect, test } from "bun:test";
import cases from "../🧫️fixtures/🧫️drop-shots/🔣️.json";

for (const sample of cases) {
  test(sample.name, () => {
    const kept = sample.order.filter((id) => !sample.moved.includes(id));
    const at = kept.indexOf(sample.target);
    if (at >= 0) kept.splice(at + Number(sample.after), 0, ...sample.order.filter((id) => sample.moved.includes(id)));
    expect(at >= 0 ? kept : sample.order).toEqual(sample.expected);
  });
}
