/** 📱 The empty-layer notice stays tappable below floating phone chrome. */
import React from "react";
import { fireEvent, render } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import fixture from "./position.json";
import { Paint2dNoPixelLayer } from "../🟦️.tsx";
vi.mock("@semio-tech/ui-react", () => ({
  SharedBorderRow: ({ children, ...props }: React.PropsWithChildren<Record<string, unknown>>) => <div {...props}>{children}</div>,
  SharedBorderRowCell: ({ children }: React.PropsWithChildren) => <div>{children}</div>,
  useTranslation: () => ({ i18n: { resolvedLanguage: "en" } }),
}));
it("keeps desktop placement and centers the notice on a narrow viewport", () => {
  const add = vi.fn(), view = render(<Paint2dNoPixelLayer notice="empty" onAdd={add} />);
  const notice = view.container.querySelector("[data-paint2d-no-layer]")!;
  for (const token of Object.values(fixture)) expect(notice.classList.contains(token)).toBe(true);
  fireEvent.click(view.getByRole("button", { name: "Add pixel layer" }));
  expect(add).toHaveBeenCalledOnce();
});
