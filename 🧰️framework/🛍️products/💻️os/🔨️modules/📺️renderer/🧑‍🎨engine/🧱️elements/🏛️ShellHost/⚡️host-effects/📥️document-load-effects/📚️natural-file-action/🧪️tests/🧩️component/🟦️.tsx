import { describe, expect, it } from "vitest";
import fixture from "./🔣️.json";
import { sendNaturalFilesToActionV1 } from "../../🟦️.ts";
import { requestFileSelectionV1 } from "../../../../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";


describe("a file import that does not go through", () => {
  it.each(fixture.attempts)("says so and finishes: $case", async ({ file, bytes, end, notices }) => {
    const told: string[] = [];
    let open = 0;
    await sendNaturalFilesToActionV1({
      spec: fixture.spec, actionId: "importMediaFile", args: new Uint8Array(), instanceId: 1, files: [new File([new Uint8Array(bytes)], file)],
      send: async () => {
        if (end !== "taken") throw new Error(end);
      },
      track: () => {
        open += 1;
        return { signal: new AbortController().signal, progress: () => {}, finish: () => void (open -= 1) };
      },
      notify: (notice) => void told.push(notice), word: () => ({ text: "", kind: "error", code: "" }) as never, show: () => {}, current: () => true,
    });
    expect([told, open]).toEqual([notices, 0]);
  });

  it("opens a new picker after a cancel, a failed opening and a choice", async () => {
    const opened: HTMLInputElement[] = [];
    const click = HTMLInputElement.prototype.click;
    let blocked = false;
    HTMLInputElement.prototype.click = function (this: HTMLInputElement) {
      opened.push(this);
      if (blocked) throw new Error("blocked");
    };
    try {
      const cancelled = requestFileSelectionV1(".json");
      opened[0]!.oncancel!(new Event("cancel"));
      expect(await cancelled).toEqual([]);
      blocked = true;
      expect(await requestFileSelectionV1(".json")).toEqual([]);
      blocked = false;
      const chosen = requestFileSelectionV1(".json");
      opened[2]!.onchange!(new Event("change"));
      expect(await chosen).toEqual([]);
      expect([new Set(opened).size, opened.map((input) => input.oncancel)]).toEqual([3, [null, null, null]]);
    } finally {
      HTMLInputElement.prototype.click = click;
    }
  });
});
