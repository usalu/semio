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

  test("every queued command and history chord dispatches through the chain, after the gesture lanes of its own shell", () => {
    const source = readFileSync(resolve(dirname(fileURLToPath(import.meta.url)), "../../📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx"), "utf8");
    const waits = [...source.matchAll(/runAfter(?:GestureLanes|Release)V1\(([^,()]+),/g)].map((call) => call[1]);
    expect(waits.length).toBeGreaterThanOrEqual(8);
    expect(new Set(waits)).toEqual(new Set(["core.scope.rootRef"]));
    expect(source).toContain('if (binding.action.action === "canvasEscape") void dispatchKey(); else chainKeyDispatch(dispatchKey);');
    expect(source).toContain("void chainKeyDispatch(() => runAfterReleaseV1(core.scope.rootRef, () => onAction({ controllerId: keyApp.controllerId, action: historyVerb })));");
    expect(source).not.toMatch(/^\s*(?:void )?onAction\(\{ controllerId: keyApp\.controllerId, action: historyVerb \}\);/m);
  });

  test("clipboard shortcuts capture paste during the trusted key and wait for the current edit", () => {
    const source = readFileSync(resolve(dirname(fileURLToPath(import.meta.url)), "../../📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx"), "utf8");
    const start = source.indexOf('["copy", "cut", "paste"].includes(commandAddress.commandId)');
    const end = source.indexOf("const target = route.target;", start);
    const clipboard = source.slice(start, end);
    const capture = clipboard.indexOf("captureSystemMediaPaste(document)");
    expect(capture).toBeGreaterThan(-1);
    expect(clipboard.indexOf("runAfterReleaseV1", capture)).toBeGreaterThan(capture);
    expect(clipboard.match(/runAfterReleaseV1/g)).toHaveLength(2);
    expect(clipboard).toContain("isCurrentEffectOwner(clipboardOwner)");
  });

  test("a tool button takes the same turn as a tool key", () => {
    const funnel = readFileSync(resolve(dirname(fileURLToPath(import.meta.url)), "../../🖱️shell-actions/🟦️.ts"), "utf8");
    expect(funnel).toContain("toolClickInTurnV1(core.scope.rootRef, activeWindowIdRef, requestedWindowId, requested,");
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
