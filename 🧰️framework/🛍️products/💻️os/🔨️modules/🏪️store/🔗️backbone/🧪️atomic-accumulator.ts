import { test, expect } from "bun:test";
import Ajv from "ajv";

test("atomic provenance fixture obeys the independent schema and oracle", async () => {
  const cases = await Bun.file(new URL("./🧪️atomic-accumulator.json", import.meta.url)).json();
  const schema = await Bun.file(new URL("./🧬️atomic-accumulator.json", import.meta.url)).json();
  expect(new Ajv().validate(schema, cases)).toBe(true);
  for (const value of cases) {
    const ids = new Set<string>();
    const first = value.rows[0];
    const canonical = (line: string) => {
      const keys = line.split(",").map(token => {
        const match = /^([0-9a-f]{64}):([1-9][0-9]*)(b|x([1-9][0-9]*))$/.exec(token);
        if (!match) return null;
        const first = BigInt(match[2]), second = match[4] ? BigInt(match[4]) : 0n;
        if (match[3] === "b" ? first > 1073741824n : first > 4294967295n || second > 4294967295n) return null;
        return [match[1], match[3] === "b" ? 1 : 0, first, second] as const;
      });
      return keys.every((key, index) => {
        if (!key) return false;
        if (!index) return true;
        const previous = keys[index - 1];
        if (!previous) return false;
        return previous[0] < key[0] || previous[0] === key[0] && (
          previous[1] < key[1] || previous[1] === key[1] && (
            previous[2] < key[2] || previous[2] === key[2] && previous[3] < key[3]));
      });
    };
    const valid = value.complete && value.rows.length > 0 && value.rows.every((r: any) => {
      const prior = ids.has(r.id); ids.add(r.id);
      return r.source === value.source && r.document === value.document && r.actor === value.actor &&
        r.actor.length > 0 && r.id.length > 0 && !prior && (r.schema === undefined || r.schema === "expected") && r.transaction.length > 0 &&
        r.transaction === first.transaction && r.tool === first.tool && /^.+#original-media$/.test(r.tool) &&
        (r.references === null || canonical(r.references));
    });
    expect(valid).toBe(value.valid);
  }
});

test("row custody remains tied to the sealed decoder", async () => {
  const source = await Bun.file(new URL("./🧩️atomic-accumulator.rs", import.meta.url)).text();
  expect(source).toContain("payload.take_row(source, &mut self.candidate, effect)");
  expect(source).toContain("source.sealed_identity() != self.source");
  expect(source).toContain("binding != &self.binding");
  expect(source).toContain("insertion.matching_slot().is_some()");
  expect(source).toContain("self.reference.step(line, effect)");
  expect(source).toContain("if rows.is_empty()");
  expect(source).toContain("!self.closing");
});
