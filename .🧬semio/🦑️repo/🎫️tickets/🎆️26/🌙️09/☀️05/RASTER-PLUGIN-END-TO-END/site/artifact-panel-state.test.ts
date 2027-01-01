import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import type { Page } from "playwright";
import { artifactLayer } from "../🔬️raster-check-driver.ts";
import cases from "./artifact-panel-state.json";

for (const state of cases) {
  test(`Artifact panel ${state.aria} ${state.open}, row ready ${state.row}`, async () => {
    const { window } = new JSDOM('<button>Artifact</button>');
    const button = window.document.querySelector("button")!;
    button.setAttribute(state.aria, String(state.open));
    let opens = 0;
    button.addEventListener("click", () => {
      opens++;
      button.setAttribute(state.aria, String(button.getAttribute(state.aria) !== "true"));
    });
    const panel = {
      or: () => panel, filter: () => panel, first: () => panel,
      evaluate: async (verify: (element: Element) => boolean) => verify(button),
      press: async (key: string) => { expect(key).toBe("Enter"); button.click(); },
    };
    const row = {
      filter: () => row, first: () => row, isVisible: async () => state.row,
      waitFor: async () => { expect(button.getAttribute(state.aria)).toBe("true"); },
    };
    const page = { getByRole: (role: string) => role === "treeitem" ? row : panel, getByText: (name: string) => name };
    try {
      await artifactLayer(page as unknown as Page, "Imported Image");
      expect(opens).toBe(state.opens);
    } finally {
      window.close();
    }
  });
}
