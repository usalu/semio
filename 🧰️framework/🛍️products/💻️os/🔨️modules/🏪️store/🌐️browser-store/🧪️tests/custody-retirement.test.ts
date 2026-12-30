import { expect, test } from "bun:test";
import Ajv from "ajv";
import { requireCompleteBrowserAcknowledgementV1, withBrowserCustodyV1 } from "../🔒️custody/🟦️.ts";
import { recoverBrowserCustodyV1 } from "../🔒️custody/🧹️recovery/🟦️.ts";
import cases from "./custody-retirement.json";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

test("the complete acknowledgement accepts only a safe count and zero retained", () => {
  const valid = new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/CompleteCustodyAcknowledgement"});
  const receipts = [...cases.map(row => row.receipt), { released: Infinity, retained: 0 }, { released: 0, retained: 0.5 }];
  for (const receipt of receipts) {
    if (valid(receipt)) expect(() => requireCompleteBrowserAcknowledgementV1(receipt)).not.toThrow();
    else expect(() => requireCompleteBrowserAcknowledgementV1(receipt)).toThrow("browser-custody.incomplete-acknowledgement");
  }
});

for (const row of cases) test(row.name, async () => {
  const calls: string[] = [];
  const locks = {
    request: async (name: string, _options: LockOptions, run: (lock: Lock) => unknown) => run({ name, mode: "exclusive" }),
  } as Pick<LockManager, "request">;
  const abort = new AbortController();
  const fail = () => abort.abort(new Error("fixture aborted"));
  if (row.cancel === "before") fail();
  await withBrowserCustodyV1(locks, "block5d", async permit => {
    const store = {
      async readCustody() {
        calls.push("current");
        return row.state === "retiring" ? null : { id: "block5d", generation: 7, state: row.state };
      },
      async retirePendingCustody(id: string, generation: number, authority: unknown) {
        expect([id, generation, authority]).toEqual(["block5d", 7, permit]);
        calls.push("retire");
        return true;
      },
      async readRetiringCustody() {
        calls.push("retiring");
        return { id: "block5d", generation: 7, state: "retiring" };
      },
      async finishCustody(id: string, generation: number, authority: unknown, acknowledgement: unknown) {
        expect([id, generation, authority]).toEqual(["block5d", 7, permit]);
        expect(acknowledgement).toBe(row.receipt);
        calls.push("finish");
        return true;
      },
    } as Parameters<typeof recoverBrowserCustodyV1>[0];
    const recovery = recoverBrowserCustodyV1(store, {
      async acknowledge(holder, options) {
        calls.push("acknowledge");
        expect(holder).toBe("browser-custody:7:block5d:7");
        expect(options?.signal).toBe(abort.signal);
        if (row.cancel === "acknowledge") fail();
        return row.receipt;
      },
    }, "block5d", permit, abort.signal);
    if (row.error) await expect(recovery).rejects.toThrow(row.error);
    else await recovery;
  });
  expect(calls).toEqual(row.calls);
});
