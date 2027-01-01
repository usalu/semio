/** 🖼️ Concurrent image loading and import expose separate cancellation controls. */
import React from "react";
import { fireEvent, render } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { Paint2dImageProgress } from "../🟦️.tsx";
import { PendingPictureV1, showPendingImportV1 } from "../../../🛠️ShellHelpers/🫥️pending-picture/🟦️.tsx";
import fixture from "./overlay-layout.json";
vi.mock("@semio-tech/ui-react", async (load) => ({ ...await load<Record<string, unknown>>(), useTranslation: () => ({ i18n: { resolvedLanguage: "en" } }) }));
it("keeps independent loading and import actions in different vertical regions", () => {
  const cancelImport = vi.fn(), cancelLoading = vi.fn(), resumeLoading = vi.fn();
  const target = { shell: {}, owner: { plugin:"raster", app:"editor", instance:1, window:"main" } };
  showPendingImportV1({ ...target, name:"photo.png", current:() => true, cancel:cancelImport });
  const content = (cancelled: boolean) => <><Paint2dImageProgress received={1} total={4} cancelled={cancelled} onCancel={cancelLoading} onResume={resumeLoading} /><PendingPictureV1 {...target} locale="en" /></>;
  const view = render(content(false));
  const loading = view.container.querySelector("[data-paint2d-image-progress]")!, pending = view.container.querySelector("[data-paint2d-pending-import]")!;
  for (const token of fixture.loading) expect(loading.classList.contains(token)).toBe(true);
  expect(loading.getAttribute("data-shared-border-edges")).toBe(fixture.loadingEdge);
  expect(loading.querySelector("button")?.parentElement).toBe(loading);
  expect(loading.querySelector("button")?.hasAttribute("data-shared-border-cell")).toBe(true);
  for (const token of fixture.import) expect(pending.parentElement?.classList.contains(token)).toBe(true);
  fireEvent.click(view.getByRole("button", { name: "Cancel import · photo.png" }));
  fireEvent.click(view.getByRole("button", { name:"Cancel", exact:true }));
  expect(cancelImport).toHaveBeenCalledOnce(); expect(cancelLoading).toHaveBeenCalledOnce();
  view.rerender(content(true));
  fireEvent.click(view.getByRole("button", { name: "Resume" }));
  expect(resumeLoading).toHaveBeenCalledOnce();
  expect(view.getByRole("progressbar").getAttribute("value")).toBe("1");
});
