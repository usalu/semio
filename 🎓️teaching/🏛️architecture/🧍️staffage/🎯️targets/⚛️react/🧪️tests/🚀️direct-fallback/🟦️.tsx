/** 📱️ Direct fallback shares the asset request with the mounted detail page. */
import { waitFor } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { mountArchive } from "@teaching/staffage-react/app";
import { bundledCatalog, CatalogStore } from "../../🔨️modules/📚️catalog/🟦️.ts";
import { memoryStorage } from "../../🔨️modules/💾️persistence/🟦️.ts";

it("uses one asset read when manifest fallback and the phone detail both need it", async () => {
  const previous = window.location.href;
  window.history.replaceState(null, "", "#/humans/walking-commuter");
  vi.stubGlobal("matchMedia", (query: string) => ({ matches: query === "(max-width: 767px)", media: query, addEventListener() {}, removeEventListener() {} }));
  const direct = vi.spyOn(bundledCatalog, "direct").mockRejectedValue(new Error("unavailable"));
  const original = bundledCatalog.asset!;
  let release!: () => void;
  const gate = new Promise<void>((resolve) => { release = resolve; });
  const asset = vi.spyOn(bundledCatalog, "asset").mockImplementation(async (...args) => { await gate; return original(...args); });
  const root = document.createElement("div"); document.body.append(root);
  const unmount = mountArchive(root, { storage: memoryStorage(), languages: ["en"] });
  try {
    await waitFor(() => expect(asset).toHaveBeenCalled(), { timeout: 60000 });
    await waitFor(() => expect(root.querySelector('[data-page="asset:walking-commuter"]')).not.toBeNull(), { timeout: 60000 });
    await new Promise((resolve) => setTimeout(resolve, 100));
    expect(asset).toHaveBeenCalledOnce();
  } finally {
    release(); unmount(); root.remove(); direct.mockRestore(); asset.mockRestore(); vi.unstubAllGlobals(); window.history.replaceState(null, "", previous);
  }
}, 90000);

it.each(["recovered", "failed", "cancelled"] as const)("settles the direct fallback as %s", async (outcome) => {
  const controller = new AbortController();
  const error = new Error("unavailable");
  const direct = vi.spyOn(bundledCatalog, "direct").mockRejectedValue(error);
  const original = bundledCatalog.asset!;
  let release!: () => void;
  const gate = new Promise<void>((resolve) => { release = resolve; });
  const asset = vi.spyOn(bundledCatalog, "asset").mockImplementation(async (...args) => {
    await gate;
    return outcome === "recovered" ? original(...args) : null;
  });
  const events: string[] = [];
  const receive = (event: Event): void => {
    const detail = (event as CustomEvent<{ error: unknown; outcome: string }>).detail;
    if (detail.error === error) events.push(detail.outcome);
  };
  window.addEventListener("staffage:preload-fallback", receive);
  try {
    const store = new CatalogStore(bundledCatalog);
    const loading = store.loadDirect("humans", "walking-commuter", controller.signal);
    await waitFor(() => expect(asset).toHaveBeenCalled(), { timeout: 60000 });
    expect(events).toEqual(["pending"]);
    if (outcome === "cancelled") controller.abort();
    release();
    await loading;
    await waitFor(() => expect(events).toEqual(["pending", outcome]));
  } finally {
    release();
    controller.abort();
    window.removeEventListener("staffage:preload-fallback", receive);
    direct.mockRestore();
    asset.mockRestore();
  }
}, 90000);
