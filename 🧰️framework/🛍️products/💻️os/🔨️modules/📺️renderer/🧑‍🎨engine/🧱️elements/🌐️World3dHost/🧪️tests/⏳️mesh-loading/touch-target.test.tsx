// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import cases from "./touch-target.json";
import { createWorldMeshLoading } from "../../⏳️mesh-loading/🟦️.ts";
import { WorldMeshLoadingPane } from "../../⏳️mesh-loading/🟦️.tsx";

afterEach(cleanup);
it.each(cases)("offers touch-sized localized mesh actions in $locale", ({ locale, labels }) => {
  const loading = createWorldMeshLoading();
  const cancel = vi.fn(), resume = vi.fn(), reset = vi.fn(), restart = vi.fn();
  loading.enter("pending", "pending"); loading.enter("cancelled", "cancelled"); loading.enter("failed", "failed");
  loading.offerAction("cancel", cancel); loading.offerAction("resume", resume); loading.offerRetry("failed", { resetCache: reset, restart });
  render(<WorldMeshLoadingPane loading={loading} locale={locale} glassClass="" />);
  for (const label of labels) {
    const button = screen.getByRole("button", { name: label });
    expect(button.classList.contains("pointer-coarse:min-h-[44px]")).toBe(true);
    expect(button.classList.contains("pointer-coarse:min-w-[44px]")).toBe(true);
    fireEvent.click(button);
  }
  expect(cancel).toHaveBeenCalledOnce(); expect(resume).toHaveBeenCalledOnce();
  expect(reset).toHaveBeenCalledOnce(); expect(restart).toHaveBeenCalledOnce();
});
