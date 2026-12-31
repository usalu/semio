import { expect, spyOn, test } from "bun:test";
import { encodePackValue } from "@semio-tech/framework/packs";
import { sendNaturalFilesToActionV1 } from "../🟦️.ts";
import cases from "../🧫️fixtures/lifecycle.json";

for (const row of cases) test(row.name, async () => {
  let active = row.active;
  const abort = new AbortController();
  const events: string[] = [];
  const warn = spyOn(console, "warn").mockImplementation(() => {});
  try {
    await sendNaturalFilesToActionV1({
      spec: { accept: [".png"], mediaType: "application/octet-stream", maximumBytes: 64 },
      actionId: "import", args: new Uint8Array(), instanceId: 1,
      files: row.files.map(name => new File(["content"], name)),
      current: () => active,
      track: name => {
        events.push("track:" + name);
        return { signal: abort.signal, progress: () => {}, finish: () => { events.push("finish:" + name); } };
      },
      send: async (_instance, _declaration, _action, _file, control) => {
        await Promise.resolve();
        if ("retirementUnconfirmed" in row && row.retirementUnconfirmed) {
          abort.abort();
          throw new Error("natural-source.unconfirmed-retirement");
        }
        if (row.retireDuringSend) active = false;
        control?.notice?.(encodePackValue({ code: "raster.imported" }));
        if (row.refused) throw new Error("file refused");
      },
      notify: (notice, name) => { events.push(notice + ":" + name); },
      word: told => ({ code: told.code, kind: "info", text: told.code }),
      show: word => { events.push("show:" + word.code); },
    });
    expect(events).toEqual(row.events);
  } finally { warn.mockRestore(); }
});
