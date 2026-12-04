import { stat } from "node:fs/promises";
import { join } from "node:path";
import type { BrowserContext, Page } from "playwright";
import type { CoreReceipt } from "./browser-fingerprint.ts";
import { editorCoreNames, verifiedCoreReceipts } from "./core-receipts.mjs";
import { observeCoreNetwork } from "./worker-core-network.ts";
import { observeChildTargets, type Lane } from "./worker-cdp.ts";

export type EditorCoreDelivery = {
  served: Record<string, CoreReceipt[]>;
  errors: string[];
  redirected: boolean;
  stats: { bufferedBytes: number; streamedBytes: number; smallBytes: number };
  verified: boolean;
};

/** 📡️ Captures page and worker delivery before the editor boots. */
export async function observeEditorCores(context: BrowserContext, page: Page, serve: string, directory: string, product: Record<string, string>) {
  const expectedCores = editorCoreNames(product);
  if (!expectedCores.length) throw new Error("The activated PDF module has no editor cores");
  const sizes = new Map(await Promise.all(expectedCores.map(async name => [name, (await stat(join(directory, name))).size] as const)));
  const received = new Map<string, CoreReceipt[]>();
  const pending = new Set<Promise<void>>();
  const setups = new Set<Promise<void>>();
  const errors: string[] = [];
  const stats = { bufferedBytes: 0, streamedBytes: 0, smallBytes: 0 };
  let redirected = false;
  const cdp = await context.newCDPSession(page);
  const lane = cdp as unknown as Lane;
  const origin = new URL(serve).origin;
  const observe = (target: Lane) => observeCoreNetwork(target, origin, sizes, received, pending, stats, () => { redirected = true; });
  try {
    await observe(lane);
    const children = await observeChildTargets(lane, observe, setups, errors);
    let final: Promise<EditorCoreDelivery> | undefined;
    return () => final ??= (async () => {
      await Promise.all([...setups]);
      await Promise.all([...pending]);
      try { await children.close(); } catch (error) { errors.push(`worker observer close: ${String(error)}`); }
      try { await cdp.detach(); } catch (error) { errors.push(`CDP detach: ${String(error)}`); }
      const served = Object.fromEntries(received);
      return { served, errors, redirected, stats, verified: errors.length === 0 && !redirected && verifiedCoreReceipts(product, expectedCores, served) };
    })();
  } catch (error) {
    await cdp.detach().catch(() => undefined);
    throw error;
  }
}
