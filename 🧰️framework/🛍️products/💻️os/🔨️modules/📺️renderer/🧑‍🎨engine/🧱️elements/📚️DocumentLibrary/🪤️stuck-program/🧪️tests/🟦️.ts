/** 🪤️ Laws: a lane is stuck only when it has not moved for the whole bound; the cover is a named dialog with one way on, in the person's language, that no window edge clips. */
import { expect, test } from "bun:test";
import { createElement } from "react";
import { JSDOM } from "jsdom";
import { renderToStaticMarkup } from "react-dom/server";
import { createStuckWatchV1 } from "../🟦️.ts";
import { StuckProgramPanelV1 } from "../🟦️.tsx";

test("progress starts the bound anew, a settled lane is forgotten", () => {
  const watch = createStuckWatchV1(20_000);
  let done = 1;
  const lane = { id: 1, progress: () => ({ done }), stage: () => "offering" };
  expect([watch.stuck([lane], 0), watch.stuck([lane], 19_000)]).toEqual([false, false]);
  done = 2;
  expect([watch.stuck([lane], 21_000), watch.stuck([lane], 40_000), watch.stuck([lane], 41_000)]).toEqual([false, false, true]);
  expect([watch.stuck([], 42_000), watch.stuck([lane], 43_000)]).toEqual([false, false]);
});

test("the cover names itself by its sentence, offers one way on and can be scrolled", () => {
  for (const [locale, unsaved, sentence, goOn] of [
    ["en", false, "Draw got stuck. Your drawing is saved.", "Go on"],
    ["de-CH", false, "Draw hängt fest. Deine Zeichnung ist gespeichert.", "Weiter"],
    ["en", true, "Draw got stuck. The last change could not be saved; everything before it is saved.", "Go on"],
  ] as const) {
    const markup = renderToStaticMarkup(createElement(StuckProgramPanelV1, { locale, unsaved, onGoOn: () => {} }));
    const label = /aria-labelledby="([^"]+)"/.exec(markup)?.[1];
    expect(markup).toContain('role="alertdialog"');
    expect(markup).toContain('aria-modal="true"');
    expect(new JSDOM(markup).window.document.getElementById(label!)?.textContent).toBe(sentence);
    expect(markup.match(/<button/g)).toHaveLength(1);
    expect(markup).toContain(`>${goOn}</button>`);
    expect(markup).toContain("overflow-y-auto");
    expect(markup).toContain("m-auto");
  }
});
