// @vitest-environment jsdom
import * as React from "react";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import fixture from "../../../🧪️tests/🎞️editor-feedback/surface-rows.json";
import { OpeningProgress } from "./opening-progress.tsx";

afterEach(cleanup);
it.each([["en", "Opening…", "Reading the document", "Rebuilding the model"], ["de", "Wird geöffnet…", "Dokument wird gelesen", "Das Modell wird neu aufgebaut"]])("renders accessible opening progress in %s", (locale, title, label, rebuilding) => {
  const view = render(<OpeningProgress locale={locale} percent={23} seconds={3} rebuilding notice><button>Action</button></OpeningProgress>);
  expect(screen.getByText(title)).toBeTruthy();
  const progress = screen.getByRole("progressbar", { name: label });
  expect(progress.getAttribute("value")).toBe("23");
  expect(progress.closest("[data-opening-progress]")?.classList.contains(fixture.opening.anchor)).toBe(true);
  expect(progress.closest("[data-shared-border-scroll]")?.getAttribute("data-shared-border-scroll")).toBe(fixture.opening.axis);
  expect(screen.getByText(new RegExp(rebuilding))).toBeTruthy();
  expect(screen.getByRole("button", { name: "Action" })).toBeTruthy();
  expect(view.container.querySelector("[data-semio-last-picture-notice]")?.textContent).not.toBe("");
  view.rerender(<OpeningProgress locale={locale} percent={null} seconds={null} rebuilding={false} notice={false} />);
  expect(screen.getByRole("progressbar", { name: label }).hasAttribute("value")).toBe(false);
  expect(view.container.querySelector("[data-semio-last-picture-notice]")?.textContent).toBe("");
});
