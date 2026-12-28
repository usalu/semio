import { render, fireEvent } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { createTerrainCompassStore } from "../../🟦️.ts";
import { WorldTerrainCompass } from "../🟦️.tsx";
import views from "./views.json";

test.each(["de", "en"])("routes only the active compass shortcuts in %s", locale => {
  const store = createTerrainCompassStore(), fly = vi.fn();
  const host = document.createElement("div");
  host.tabIndex = 0;
  document.body.append(host);
  const stop = store.pilot(fly);
  let reserved = false;
  const view = render(<WorldTerrainCompass store={store} locale={locale} hostRef={{ current: host }} keyBound={() => reserved} />);
  try {
    host.focus();
    for (const [code, label, id] of views) {
      const button = view.getAllByRole("button").find(node => node.getAttribute("aria-keyshortcuts") === label)!;
      fly.mockClear();
      const chord = { code, shiftKey: true };
      reserved = true;
      fireEvent.keyDown(host, chord);
      reserved = false;
      fireEvent.keyDown(host, { code });
      fireEvent.keyDown(button, chord);
      expect(fly).not.toHaveBeenCalled();
      fireEvent.keyDown(host, chord);
      fireEvent.click(button);
      expect(fly.mock.calls).toEqual([[id], [id]]);
    }
  } finally {
    view.unmount();
    stop();
    host.remove();
  }
});
