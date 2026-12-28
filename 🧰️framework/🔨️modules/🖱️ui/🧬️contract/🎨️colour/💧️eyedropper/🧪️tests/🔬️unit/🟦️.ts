/** 🧪️ The eyedropper interface against a stand-in for the browser class. */
import { describe, expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🔣️.json";
import { screenEyedropper } from "../../🟦️";

describe("screen eyedropper", () => {
  test("a host without the class has no eyedropper", () => {
    expect(screenEyedropper({})).toBe(null);
  });

  test("shared outcomes", async () => {
    for (const row of fixture.outcomes) {
      class EyeDropper {
        async open() {
          if (row.error) throw Object.assign(new Error(row.error), { name: row.error });
          return { sRGBHex: row.value };
        }
      }
      expect(await screenEyedropper({ EyeDropper })!.pick(new AbortController().signal), row.name).toEqual(row.result as never);
    }
  });

  test("an aborted signal never opens", async () => {
    let opened = 0;
    class EyeDropper {
      async open() {
        opened += 1;
        return { sRGBHex: "#000000" };
      }
    }
    const abort = new AbortController();
    abort.abort();
    expect(await screenEyedropper({ EyeDropper })!.pick(abort.signal)).toEqual({ status: "cancelled" } as never);
    expect(opened).toBe(0);
  });
});
