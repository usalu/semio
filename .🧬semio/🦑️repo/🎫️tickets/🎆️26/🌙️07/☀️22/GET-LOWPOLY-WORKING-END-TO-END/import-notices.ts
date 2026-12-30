/** 📬️ Detects transient terminal import failures while a browser journey waits for the admitted edit. */
import assert from "node:assert/strict";
import type { Page } from "playwright";

export const IMPORT_FAILURES = ["import-command-limit", "import-size-limit", "import-storage-full", "import-failed", "import-unconfirmed"].map(code => `shell.documentTransfer.${code}`);

/** 🔔️ Retains new notice codes even when the shell removes or reuses the notice element. */
export function observeImportFailures(codes: readonly string[]) {
  const marker = "[data-semio-transient-notice]";
  const found = new Set<string>();
  const record = (code: string | null) => {
    if (code !== null && codes.includes(code)) found.add(code);
  };
  const inspect = (records: MutationRecord[]) => {
    for (const change of records) {
      if (change.type === "attributes" && change.target instanceof Element && change.target.matches(marker)) {
        record(change.oldValue);
        record(change.target.getAttribute("data-notice-code"));
      }
      for (const node of change.addedNodes) {
        if (!(node instanceof Element)) continue;
        if (node.matches(marker)) record(node.getAttribute("data-notice-code"));
        for (const child of node.querySelectorAll(marker)) record(child.getAttribute("data-notice-code"));
      }
    }
  };
  const observer = new MutationObserver(inspect);
  observer.observe(document.body, { childList: true, subtree: true, attributes: true, attributeOldValue: true, attributeFilter: ["data-notice-code"] });
  return { finish() { inspect(observer.takeRecords()); observer.disconnect(); return [...found]; } };
}

/** 🛎️ Runs an import journey with the actual shell notice observer installed before submission. */
export async function assertSuccessfulImport(page: Page, run: () => Promise<unknown>) {
  const notice = await page.evaluateHandle(observeImportFailures, IMPORT_FAILURES);
  try {
    await run();
    assert.deepEqual(await notice.evaluate(observed => observed.finish()), [], "an admitted import showed a failure notice before it completed");
  } finally {
    await notice.evaluate(observed => observed.finish()).catch(() => undefined);
    await notice.dispose().catch(() => undefined);
  }
}
