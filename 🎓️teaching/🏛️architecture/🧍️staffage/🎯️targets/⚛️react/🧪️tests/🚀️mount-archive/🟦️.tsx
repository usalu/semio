/** 🚀️ Smoke case of the archive app: it mounts on a root element and asks for a language in both languages when none is known.
 * @see ../../📦️packages/🟦️typescript/📚️app/🟦️.tsx */
import { fireEvent, waitFor, within } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { memoryStorage } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { bundledCatalog, type CatalogSource } from "../../🔨️modules/📚️catalog/🟦️.ts";
import { mountArchive } from "@teaching/staffage-react/app";
import { warmWorkspace } from "../../🔨️modules/🏠️overview/🦥️pages/🟦️.tsx";

it("renders a main landmark with an English and a German heading", async () => {
  const root = document.createElement("div");
  document.body.append(root);
  const manifest = vi.fn(bundledCatalog.manifest);
  const unmount = mountArchive(root, { storage: memoryStorage(), languages: [], catalog: { manifest, category: async () => null } });
  try {
    await waitFor(() => expect(root.querySelector("main")).not.toBeNull());
    expect([...root.querySelectorAll("h1")].map((heading) => heading.lang)).toEqual(["en", "de"]);
    expect(manifest).not.toHaveBeenCalled();
    fireEvent.click(within(root).getByRole("button", { name: "English" }));
    await waitFor(() => expect(manifest).toHaveBeenCalledOnce());
  } finally {
    unmount();
    root.remove();
  }
});

it("warms the asset named in the startup address and cancels that work on unmount", async () => {
  const previous = window.location.href;
  const root = document.createElement("div");
  document.body.append(root);
  window.history.replaceState(null, "", "#/humans/walking-commuter");
  const warm = vi.fn<NonNullable<CatalogSource["warm"]>>(async () => undefined);
  const unmount = mountArchive(root, { storage: memoryStorage(), languages: ["en-US"], catalog: { manifest: bundledCatalog.manifest, category: async () => null, asset: async () => null, warm } });
  try {
    await waitFor(() => expect(warm).toHaveBeenCalledOnce());
    expect(warm).toHaveBeenCalledWith(expect.objectContaining({ id: "humans" }), "walking-commuter", expect.any(AbortSignal));
  } finally {
    unmount();
    root.remove();
    window.history.replaceState(null, "", previous);
  }
  expect(warm.mock.calls[0]?.[2].aborted).toBe(true);
});

it("warms playground code without mounting a pane, then opens the playground from its address", async () => {
  const previous = window.location.href;
  const root = document.createElement("div");
  document.body.append(root);
  window.history.replaceState(null, "", "#/");
  const unmount = mountArchive(root, { storage: memoryStorage(), languages: ["en-US"], catalog: { manifest: bundledCatalog.manifest, category: async () => null, asset: async () => null } });
  try {
    await waitFor(() => expect(root.querySelector("main")).not.toBeNull());
    await warmWorkspace("playground");
    expect(root.querySelector('[data-page="playground"]')).toBeNull();
    window.location.hash = "#/playground/plan";
    await waitFor(() => expect(root.querySelector('[data-page="playground"] [data-stage="plan"]')).not.toBeNull());
  } finally {
    unmount();
    root.remove();
    window.history.replaceState(null, "", previous);
  }
});
