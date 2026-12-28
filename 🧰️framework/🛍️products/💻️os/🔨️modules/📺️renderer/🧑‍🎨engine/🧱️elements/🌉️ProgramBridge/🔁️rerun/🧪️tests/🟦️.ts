/** 🔁️ The web shell's rerun rule follows the cases shared with the native shell. */
import { expect, it } from "vitest";
import { createRerunLedgerV1, HELD_BYTES, HELD_CAPACITY, RERUN_LIMIT, type HeldActionV1 } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const unconfirmed = (held: readonly HeldActionV1<null>[]): string[] => held.map(entry => `unconfirmed:${entry.operation}`);

it("keeps the shared bounds", () => expect([fixture.limit, fixture.capacity, fixture.bytes]).toEqual([RERUN_LIMIT, HELD_CAPACITY, HELD_BYTES]));

for (const example of fixture.cases) {
  it(example.name, () => {
    const ledger = createRerunLedgerV1<null>();
    for (const step of example.steps) {
      const [kind, first, second, third] = step.event as [string, (number | string)?, (number | string | null)?, number?];
      let told: string[] = [];
      if (kind === "hold") told = unconfirmed(ledger.hold(BigInt(first!), Number(second), third!, null));
      else if (kind === "dispatch") ledger.dispatched(String(first));
      else if (kind === "settle") {
        const verdict = ledger.settle(BigInt(first!), second === null ? null : String(second));
        if (verdict) told = [verdict.kind === "rerun" ? `rerun:${verdict.held.operation}:${verdict.held.attempt}` : `${verdict.kind}:${verdict.held.operation}`];
      } else told = unconfirmed(ledger.close());
      expect(told).toEqual(step.expect);
    }
  });
}
