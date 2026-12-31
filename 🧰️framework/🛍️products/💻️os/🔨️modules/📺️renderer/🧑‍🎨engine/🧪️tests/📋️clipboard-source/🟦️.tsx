import { expect, it } from "vitest";
import { chooseClipboardSourceV1, OpenWithPromptHostV1 } from "../../🧱️elements/🏛️ShellHost/🧭️open-with/🟦️.tsx";

it.each([["en", "App clipboard", "System clipboard", "Paste"], ["de", "App-Zwischenablage", "Systemzwischenablage", "Einfügen"]])("offers both sources in %s", async (locale, retained, system, submit) => {
  const host = new OpenWithPromptHostV1();
  const pending = chooseClipboardSourceV1(host, locale, new AbortController().signal);
  const view = host.snapshot()!;
  expect(view.options).toEqual([{ id: "retained", label: retained }, { id: "system", label: system }]);
  expect(view.text?.submit).toBe(submit);
  host.choose(view.id, "system");
  expect(await pending).toBe("system");
});

it("returns null for cancellation, abort and supersession", async () => {
  const host = new OpenWithPromptHostV1(), controller = new AbortController();
  const first = chooseClipboardSourceV1(host, "en", controller.signal);
  const second = chooseClipboardSourceV1(host, "en", controller.signal);
  expect(await first).toBeNull();
  host.cancel(host.snapshot()!.id);
  expect(await second).toBeNull();
  const third = chooseClipboardSourceV1(host, "en", controller.signal);
  controller.abort();
  expect(await third).toBeNull();
});
