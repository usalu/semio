/** 🧪️ The boot failure screen against shared cases. */
import { expect, mock, test } from "bun:test";
import { BOOT_WITHOUT_SAVED_KEY } from "../../../../../../../../../🔨️modules/🚥️boot-progress/🟦️.ts";
import { staticBootText } from "../../🟦️.ts";
import { showBootFailureV1 } from "../🟦️.ts";
import cases from "../🧫️fixtures/🔣️.json";

for (const entry of cases) {
  test(entry.name, async () => {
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
