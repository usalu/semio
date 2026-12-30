/** 🧪 Ticket-only candidate: bounded input operations on a real browser page. */
import type { Page } from "playwright";
import { openedUiOwnerV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/🔒️adapter/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/🧬️schema/📏️policy.json";

export function openedInputCandidateV1(page: Page, signal: AbortSignal) {
  const owner = openedUiOwnerV1(page, signal), active = new Set<Promise<unknown>>();
  let closed = false;
  const check = () => { if (closed) throw Error("UI test port is closed"); signal.throwIfAborted(); };
  const one = async (selector: string) => {
    check();
    const locator = page.locator(selector);
    await locator.first().waitFor({ state: "visible", timeout: policy.selectorTimeoutMs });
    if (await locator.count() !== 1) throw Error("Interaction requires exactly one element");
    check();
    return locator;
  };
  const track = <T>(work: () => Promise<T>): Promise<T> => {
    check();
    const operation = Promise.resolve().then(work);
    const promise = new Promise<T>((resolve, reject) => {
      let done = false, stopping = false;
      const settle = (error?: unknown, value?: T) => {
        if (done) return;
        done = true;
        clearTimeout(timer);
        signal.removeEventListener("abort", abort);
        if (error !== undefined) reject(error); else resolve(value as T);
      };
      const stop = (error: unknown) => {
        if (stopping) return;
        stopping = true;
        void (async () => {
          await page.close().catch(() => undefined);
          await operation.catch(() => undefined);
          settle(error);
        })();
      };
      const abort = () => stop(signal.reason ?? Error("Cancelled"));
      const timer = setTimeout(() => stop(Error("Interaction deadline exceeded")), policy.operationTimeoutMs);
      signal.addEventListener("abort", abort, { once: true });
      if (signal.aborted) abort();
      operation.then(value => {
        if (!stopping) {
          try { check(); settle(undefined, value); } catch (error) { settle(error); }
        }
      }, error => { if (!stopping) settle(error); });
    });
    active.add(promise);
    void promise.then(() => active.delete(promise), () => active.delete(promise));
    return promise;
  };
  return {
    ui: owner.ui,
    fill: (selector: string, value: string) => track(async () => {
      if (value.length > policy.maxValueChars) throw Error("Input exceeds its bound");
      await (await one(selector)).fill(value, { timeout: policy.selectorTimeoutMs });
    }),
    blur: (selector: string) => track(async () => { await (await one(selector)).blur({ timeout: policy.selectorTimeoutMs }); }),
    inputValue: (selector: string) => track(async () => {
      const value = await (await one(selector)).inputValue({ timeout: policy.selectorTimeoutMs });
      if (value.length > policy.maxValueChars) throw Error("Input exceeds its bound");
      return value;
    }),
    async finish() { closed = true; if (active.size) await page.close().catch(() => undefined); await Promise.allSettled([...active]); await owner.finish(); }
  };
}
