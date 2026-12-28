import { expect, test } from "bun:test";
import * as React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { JSDOM } from "jsdom";
import { SharedBorderPrompt } from "./🟦️.tsx";

test("prompt exposes a message, action, and alert semantics", () => {
  const html = renderToStaticMarkup(<SharedBorderPrompt message="Unavailable" alert><button>Retry</button></SharedBorderPrompt>);
  const document = new JSDOM(html).window.document;
  expect(document.querySelector("[role=alert]")?.textContent).toContain("Unavailable");
  expect(document.querySelector("button")?.textContent).toBe("Retry");
  expect(document.querySelector("[data-shared-border-frame]")).not.toBeNull();
});
