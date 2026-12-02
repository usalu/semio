// #region 🧲️Header
/** 💾️ The natural save corpus verifies revision retries, bounded exhaustion and cancellation. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { describe, expect, it } from "vitest";
import Ajv from "ajv";
import { SAVED_REVISION_CHANGED_MESSAGE, SAVE_REVISION_ATTEMPT_LIMIT, saveNewestRevisionV1 } from "../../💾️natural-save-settle/🟦️.ts";
import corpus from "../🧫️fixtures/🧫️natural-save-settle/🔣️.json";
import schema from "../🧫️fixtures/🧫️natural-save-settle/📐️.json";
// #endregion 🔌️Adapters

//#region 🧪️Laws
type Row = { readonly name: string; readonly script: readonly ("ok" | "changed" | "other")[]; readonly abortAfter?: number; readonly outcome: string; readonly attempts: number; readonly retries: number };
const rows = corpus.rows as unknown as readonly Row[];

describe("💾️ natural save settle", () => {
  it("declares the corpus bound", () => {
    expect(corpus.maxAttempts).toBe(SAVE_REVISION_ATTEMPT_LIMIT);
  });

  it("admits every corpus row through its schema (Ajv, third party)", () => {
    const validate = new Ajv({ strict: true }).compile(schema);
    expect(validate(corpus), JSON.stringify(validate.errors)).toBe(true);
  });

  for (const row of rows) {
    it(row.name, async () => {
      const controller = new AbortController();
      let attempts = 0;
      let retries = 0;
      const result = await saveNewestRevisionV1(async () => {
        attempts += 1;
        const step = row.script[attempts - 1]!;
        if (attempts === row.abortAfter) controller.abort(new Error("aborted"));
        if (step === "changed") throw new Error(SAVED_REVISION_CHANGED_MESSAGE);
        if (step === "other") throw new Error("boom");
        return "value";
      }, { signal: controller.signal, onRetry: () => { retries += 1; } }).then((value) => value, (error: unknown) => {
        return error instanceof Error ? error.message : String(error);
      });
      expect({ outcome: result, attempts, retries }).toEqual({ outcome: row.outcome, attempts: row.attempts, retries: row.retries });
    });
  }

  it("never starts an attempt on an already aborted signal", async () => {
    const reason = new Error("early");
    await expect(saveNewestRevisionV1(async () => "x", { signal: AbortSignal.abort(reason) })).rejects.toBe(reason);
  });
});
//#endregion 🧪️Laws
