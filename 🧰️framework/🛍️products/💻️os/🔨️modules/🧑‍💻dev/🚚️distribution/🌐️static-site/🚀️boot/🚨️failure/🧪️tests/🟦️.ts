/** 🧪️ The boot failure screen against shared cases. */
import { expect, mock, test } from "bun:test";
import { JSDOM } from "jsdom";
import { BOOT_WITHOUT_SAVED_KEY } from "../../../../../../../../../🔨️modules/🚥️boot-progress/🟦️.ts";
import { staticBootText } from "../../🟦️.ts";
import { showBootFailureV1 } from "../🟦️.ts";
import layout from "../../📐️layout/🧪️tests/🔣️.json";
import cases from "../🧫️fixtures/🔣️.json";
import refusals from "../🧫️fixtures/recovery-refusal.json";

for (const entry of refusals) {
  test(`recovery controls remain usable after browser refusals (${entry.languages[0]})`, async () => {
    const { document } = new JSDOM().window;
    const reload = mock(() => {});
    showBootFailureV1(document.body, { code: "plugin.guest-panic" }, {
      text: key => staticBootText(entry.languages, key),
      saved: true,
      reload,
      copy: () => {
        if (entry.clipboard === "unavailable") throw new Error("clipboard unavailable");
        return Promise.reject(new Error("clipboard denied"));
      },
      storage: { setItem: () => { throw new Error("storage denied"); } },
    });
    const [retry, without, copy] = document.querySelectorAll("button");
    expect(document.body.style.overflow).toBe("auto");
    for (const control of document.querySelectorAll("button")) {
      expect(control.style.minBlockSize).toBe(layout.minControlHeight + "px");
      expect(parseFloat(control.style.borderBlockStart)).toBe(layout.seam);
    }
    without!.click();
    expect(document.querySelector('[role="status"]')?.textContent).toBe(entry.storage);
    expect(reload).not.toHaveBeenCalled();
    copy!.click();
    await Promise.resolve();
    expect(document.querySelector('[role="status"]')?.textContent).toBe(entry.copy);
    expect(document.querySelector("code")?.textContent).toBe("plugin.guest-panic");
    retry!.click();
    expect(reload).toHaveBeenCalledTimes(1);
  });
}

for (const entry of cases) {
  test(entry.name, async () => {
    const { document } = new JSDOM().window;
    const view = document.createElement("div"), reload = mock(() => {}), setItem = mock((_key: string, _value: string) => {}), copy = mock(async (_value: string) => {});
    view.innerHTML = "<div>Preparing the app … 48 s</div><progress></progress>";
    document.body.replaceChildren(view);
    showBootFailureV1(view, entry.error, { text: (key) => staticBootText(entry.languages, key), saved: entry.saved, reload, storage: { setItem }, copy });
    const buttons = [...view.querySelectorAll("button")];
    expect(view.getAttribute("role")).toBe("alert");
    expect(view.querySelector("progress")).toBeNull();
    expect(view.querySelector("p")!.textContent).toBe(entry.message);
    expect(buttons.map((button) => button.textContent!)).toEqual(entry.buttons);
    expect(view.querySelector("code")!.textContent).toBe(entry.code);
    expect(document.activeElement).toBe(buttons[0]!);
    buttons.at(-1)!.click();
    expect(copy).toHaveBeenCalledWith(entry.code);
    buttons[0]!.click();
    expect(setItem).not.toHaveBeenCalled();
    if (entry.saved) {
      buttons[1]!.click();
      expect(setItem).toHaveBeenCalledWith(BOOT_WITHOUT_SAVED_KEY, "1");
      expect(reload).toHaveBeenCalledTimes(2);
    }
  });
}
