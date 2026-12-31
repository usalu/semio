/** 🖼️ Concurrent image loading and import expose separate cancellation controls. */
import React from "react";
import { fireEvent, render } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { Paint2dImageProgress } from "../🟦️.tsx";
import { PendingPictureV1, showPendingImportV1 } from "../../../🛠️ShellHelpers/🫥️pending-picture/🟦️.tsx";
import fixture from "./overlay-layout.json";
vi.mock("@semio-tech/ui-react", async (load) => ({ ...await load<Record<string, unknown>>(), useTranslation: () => ({ i18n: { resolvedLanguage: "en" } }) }));
it("keeps independent loading and import actions in different vertical regions", () => {
  const cancelImport = vi.fn(), cancelLoading = vi.fn();
  const target = { shell: {}, owner: { plugin:"raster", app:"editor", instance:1, window:"main" } };
  showPendingImportV1({ ...target, name:"photo.png", current:() => true, cancel:cancelImport });
  const view = render(<><Paint2dImageProgress received={1} total={4} cancelled={false} onCancel={cancelLoading} onResume={() => {}} /><PendingPictureV1 {...target} locale="en" /></>);
  const loading = view.container.querySelector("[data-paint2d-image-progress]")!, pending = view.container.querySelector("[data-paint2d-pending-import]")!;
  for (const token of fixture.loading) expect(loading.classList.contains(token)).toBe(true);
  for (const token of fixture.import) expect(pending.parentElement?.classList.contains(token)).toBe(true);
  fireEvent.click(view.getByRole("button", { name: "Cancel import · photo.png" }));
  fireEvent.click(view.getByRole("button", { name:"Cancel", exact:true }));
  expect(cancelImport).toHaveBeenCalledOnce(); expect(cancelLoading).toHaveBeenCalledOnce();
});
