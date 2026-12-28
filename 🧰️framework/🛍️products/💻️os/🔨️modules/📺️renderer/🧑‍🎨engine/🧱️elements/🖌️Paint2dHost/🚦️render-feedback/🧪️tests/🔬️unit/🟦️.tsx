import { expect, test } from "bun:test";
import * as React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { JSDOM } from "jsdom";
import { PaintFeedback } from "../../🟦️.tsx";

test("paint feedback exposes switching, progress, cancellation and failures in each locale", () => {
  for (const [language, switching, rendering, cancel] of [["en", "Switching tools", "Rendering image", "Cancel rendering"], ["de", "Werkzeug wird gewechselt", "Bild wird gerendert", "Rendern abbrechen"]]) {
    const html = renderToStaticMarkup(<PaintFeedback language={language} switching failure="GPU unavailable" progress={{pending:true,completed:3,total:10,error:null}} onCancel={() => {}} />);
    const document = new JSDOM(html).window.document;
    expect(document.body.textContent).toContain(switching);
    expect(document.querySelector("progress")?.getAttribute("aria-label")).toBe(rendering);
    expect(document.querySelector("progress")?.getAttribute("value")).toBe("3");
    expect(document.querySelector("button")?.textContent).toBe(cancel);
    expect(document.querySelector("[role=alert]")?.textContent).toContain("GPU unavailable");
  }
});
