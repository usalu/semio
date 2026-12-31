// @vitest-environment jsdom
/** 🧯️ Law: a start that throws ends the loading card in a failure with a retry and the details, on the neutral crash cases. */
import { afterEach, describe, expect, it, vi } from "vitest";
import crash from "./🧫️fixtures/🧯️crash.json" with { type: "json" };
import { bootProgressScript } from "../🟦️.ts";

const start = () => new Function(bootProgressScript([], "#root [data-ready]", "[]"))();

describe("🧯️ a start that throws", () => {
  afterEach(() => {
    vi.useRealTimers();
    document.body.innerHTML = "";
  });
  for (const row of crash.cases)
    it(row.name, async () => {
      vi.useFakeTimers();
      document.title = "remodel";
      Object.defineProperty(navigator, "languages", { configurable: true, value: ["en"] });
      document.body.innerHTML = '<div id="root"></div>';
      start();
      document.getElementById("root")!.innerHTML = row.root;
      if (row.error !== null) window.dispatchEvent(new ErrorEvent("error", { error: new Error(row.error) }));
      await vi.advanceTimersByTimeAsync(3000);
      const card = document.getElementById("semio-boot")!;
      expect(card.querySelector("p")!.textContent).toBe(row.heading);
      expect([...card.querySelectorAll("button")].map((button) => button.textContent)).toEqual(row.heading.endsWith("start.") ? ["Try again", "Download details"] : []);
    });
});
