/** ⛓️ Laws of the keyboard dispatch chain: eight rapid presses run strictly one after another in press order, and a failing press does not stop the chain. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createKeyChainV1 } from "../🟦️.ts";

describe("key chain", () => {
  test("eight rapid presses never overlap and keep their order", async () => {
    const chain = createKeyChainV1();
    let running = 0, peak = 0;
    const order: number[] = [];
    const runs = Array.from({ length: 8 }, (_, index) => chain(async () => {
      running += 1; peak = Math.max(peak, running);
      await new Promise(resolve => setTimeout(resolve, 5));
      order.push(index); running -= 1;
    }));
    await Promise.all(runs);
    expect(peak).toBe(1);
    expect(order).toEqual([0, 1, 2, 3, 4, 5, 6, 7]);
  });

  test("a failing press does not stop the chain", async () => {
    const chain = createKeyChainV1();
    const failed = chain(async () => { throw new Error("refused"); });
    await expect(failed).rejects.toThrow("refused");
    await expect(chain(async () => "next")).resolves.toBe("next");
  });

  test("every bound command and history chord dispatches through the chain, after the gesture lanes", () => {
    const source = readFileSync(resolve(dirname(fileURLToPath(import.meta.url)), "../../📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx"), "utf8");
    expect(source).toContain("event.preventDefault(); void chainKeyDispatch(() => runAfterGestureLanesV1(() => onAction({ ...binding.action }))); return;");
    expect(source).toContain("void chainKeyDispatch(() => runAfterGestureLanesV1(() => onAction({ controllerId: keyApp.controllerId, action: historyVerb })));");
    expect(source).not.toMatch(/^\s*(?:void )?onAction\(\{ controllerId: keyApp\.controllerId, action: historyVerb \}\);/m);
  });

  test("a press waits for its predecessor without a timeout", async () => {
    const chain = createKeyChainV1();
    let release!: () => void;
    void chain(() => new Promise<void>(resolve => { release = resolve; }));
    let ran = false;
    const second = chain(async () => { ran = true; });
    await new Promise(resolve => setTimeout(resolve, 60));
    expect(ran).toBe(false);
    release();
    await second;
    expect(ran).toBe(true);
  });
});
