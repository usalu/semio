import { expect, test } from "bun:test";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { getByRole } from "@testing-library/dom";
import { JSDOM } from "jsdom";
import { documentsForShellV1, type ShellDocumentHostV1 } from "../🟦️.tsx";
import cases from "./cases.json" with { type: "json" };

test.each(cases)("$locale save indicator says $message", ({ locale, persisted, pending, following, failure, message, actions }) => {
  const library = documentsForShellV1({});
  library.documentLibraryViewV1.bind({ activeKey: () => "drawing" } as unknown as ShellDocumentHostV1);
  const view = renderToStaticMarkup(createElement(library.ShellDocumentSaveStateV1, {
    locale, following,
    status: { persisted, pendingMutations: pending, remote: { kind: "detached" }, ...(failure ? { writeFailure: { code: failure } } : {}) },
  }));
  const dom = new JSDOM(view);
  try {
    const indicator = getByRole(dom.window.document.body, "status"), sentence = indicator.querySelector("span")!;
    expect(sentence.textContent).toBe(message);
    expect([...indicator.querySelectorAll("button")].map((button) => button.textContent)).toEqual(actions);
    if (failure === "browser-quota") expect(sentence.title).toContain("storage is full");
  } finally { dom.window.close(); }
});
