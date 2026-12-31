import { expect, test } from "bun:test";
import Ajv from "ajv";
import { unzipSync } from "fflate";
import fixture from "./🔣️notice.json";
import { deliverIconExport } from "../../📤️export/📬️delivery/🟦️.ts";

const schema = { type: "object", required: ["version", "filenames", "bundle", "failure"], properties: { version: { const: 1 }, filenames: { type: "array", items: { type: "string" }, minItems: 2 }, bundle: { type: "string" }, failure: { type: "string" } }, additionalProperties: false };
const items = fixture.filenames.map(filename => ({ filename, request: { format: "svg" } }));

test("an export is announced only after its real bundle is handed out", async () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const events: string[] = [];
  const outcome = await deliverIconExport(items, { owner: "shooting", locale: () => "en", render: async () => ({ dataUrl: "data:image/svg+xml,%3Csvg%2F%3E" }), download: file => { events.push(`download:${file.filename}`); expect(Object.keys(unzipSync(file.bytes))).toEqual(fixture.filenames); }, copy: async () => {}, yieldToHost: async () => {}, announce: (text, status) => { if (status) events.push(`${status}:${text}`); } });
  expect(outcome).toBe("done");
  expect(events).toEqual([`download:${fixture.bundle}`, `done:Exported “${fixture.bundle}”.`]);
});

test("a failed download never announces a successful export", async () => {
  const statuses: string[] = [];
  const outcome = await deliverIconExport(items, { owner: "shooting", locale: () => "en", render: async () => ({ dataUrl: "data:image/svg+xml,%3Csvg%2F%3E" }), download: () => { throw Error(fixture.failure); }, copy: async () => {}, yieldToHost: async () => {}, announce: (_text, status) => { if (status) statuses.push(status); } });
  expect(outcome).toBe("failed");
  expect(statuses).toEqual(["failed"]);
});

test("clipboard delivery announces success only after the copy completes", async () => {
  const events: string[] = [];
  const outcome = await deliverIconExport([{ filename: "Front.svg", request: { delivery: "clipboard" } }], { owner: "shooting", locale: () => "de", render: async request => request.format === "svg" ? { dataUrl: "data:image/svg+xml,%3Csvg%2F%3E", svgMarkup: "<svg/>" } : { dataUrl: "data:image/png;base64,cG5n" }, download: () => { throw Error("unexpected download"); }, copy: async () => { events.push("copy"); }, yieldToHost: async () => {}, announce: (text, status) => { if (status) events.push(`${status}:${text}`); } });
  expect(outcome).toBe("done");
  expect(events).toEqual(["copy", "done:Zeichnung in die Zwischenablage kopiert."]);
});


test("export completion reports source mesh approximation in each language", async () => {
  for (const [locale, label] of [["en", "Cuts use an approximate preview mesh."], ["de", "Die Schnitte verwenden ein angenähertes Vorschaunetz."]] as const) {
    const events: { text: string; warning?: boolean }[] = [];
    await deliverIconExport([{ filename: "Front.svg", request: { format: "svg" } }], {
      owner: "shooting", locale: () => locale,
      render: async () => ({ dataUrl: "data:image/svg+xml,%3Csvg%2F%3E", diagnostics: [{ code: "source-mesh-approximation" as const }] }),
      download: () => {}, copy: async () => {}, yieldToHost: async () => {},
      announce: (text, outcome, warning) => { if (outcome === "done") events.push({ text, warning }); },
    });
    expect(events).toHaveLength(1);
    expect(events[0]!.text).toContain(label);
    expect(events[0]!.warning).toBe(true);
  }
});


test("a partial export failure retains the warning for the rendered approximate file", async () => {
  const events: { text: string; warning?: boolean }[] = [];
  const outcome = await deliverIconExport([{ filename: "one.svg", request: { id: 1 } }, { filename: "two.svg", request: { id: 2 } }], {
    owner: "shooting", locale: () => "en",
    render: async request => { if (request.id === 2) throw Error("failed"); return { dataUrl: "data:image/svg+xml,%3Csvg%2F%3E", diagnostics: [{ code: "source-mesh-approximation" as const }] }; },
    download: () => {}, copy: async () => {}, yieldToHost: async () => {},
    announce: (text, state, warning) => { if (state === "failed") events.push({ text, warning }); },
  });
  expect(outcome).toBe("failed");
  expect(events).toHaveLength(1);
  expect(events[0]!.text).toContain("Cuts use an approximate preview mesh.");
  expect(events[0]!.warning).toBe(true);
});


test("native bore fallback is localized for each delivered format and clipboard", async () => {
  const svg = '<svg xmlns="http://www.w3.org/2000/svg" width="10mm" height="10mm" viewBox="0 0 10 10"><path d="M0 0 L10 10"/></svg>';
  for (const [locale, label] of [["en", "The exact cut was unavailable; the bore uses an analytic approximation."], ["de", "Der exakte Schnitt war nicht verfügbar; die Bohrung wird analytisch angenähert dargestellt."]] as const) {
    for (const filename of ["front.png", "front.svg", "front.pdf", "front.dxf", "clipboard.svg"]) {
      const notices: string[] = [];
      const outcome = await deliverIconExport([{ filename, request: filename === "clipboard.svg" ? { delivery: "clipboard" } : {} }], {
        owner: "shooting", locale: () => locale,
        render: async request => ({ dataUrl: request.format === "png" ? "data:image/png;base64,cG5n" : "data:image/svg+xml,%3Csvg%2F%3E", svgMarkup: svg, diagnostics: [{ code: "native-bore-fallback" as const }] }),
        download: () => {}, copy: async () => {}, yieldToHost: async () => {},
        announce: (text, state, warning) => { if (state === "done") { expect(warning).toBe(true); notices.push(text); } },
      });
      expect({ filename, outcome }).toEqual({ filename, outcome: "done" }); expect(notices).toHaveLength(1); expect(notices[0]).toContain(label);
    }
  }
});

test("failed clipboard render does not leak undelivered diagnostics", async () => {
  const notices: { text: string; warning?: boolean }[] = [];
  const outcome = await deliverIconExport([{ filename: "copy.svg", request: { delivery: "clipboard" } }], {
    owner: "shooting", locale: () => "en",
    render: async request => { if (request.format === "png") throw Error("png failed"); return { dataUrl: "data:image/svg+xml,%3Csvg%2F%3E", svgMarkup: "<svg/>", diagnostics: [{ code: "native-bore-fallback" as const }] }; },
    download: () => {}, copy: async () => {}, yieldToHost: async () => {},
    announce: (text, state, warning) => { if (state === "failed") notices.push({ text, warning }); },
  });
  expect(outcome).toBe("failed"); expect(notices).toHaveLength(1); expect(notices[0]!.warning).toBeUndefined();
  expect(notices[0]!.text).not.toContain("analytic approximation");
});


test("mixed delivered artifacts retain each distinct warning", async () => {
  const notices: { text: string; warning?: boolean }[] = [];
  const outcome = await deliverIconExport([{ filename: "mesh.svg", request: { kind: "mesh" } }, { filename: "bore.svg", request: { kind: "bore" } }], {
    owner: "shooting", locale: () => "en",
    render: async request => ({ dataUrl: "data:image/svg+xml,%3Csvg%2F%3E", diagnostics: [{ code: request.kind === "mesh" ? "source-mesh-approximation" as const : "native-bore-fallback" as const }] }),
    download: () => {}, copy: async () => {}, yieldToHost: async () => {},
    announce: (text, state, warning) => { if (state === "done") notices.push({ text, warning }); },
  });
  expect(outcome).toBe("done"); expect(notices).toHaveLength(1); expect(notices[0]!.warning).toBe(true);
  expect(notices[0]!.text).toContain("approximate preview mesh"); expect(notices[0]!.text).toContain("analytic approximation");
});

test("a later clipboard failure retains warning for a file already delivered", async () => {
  const notices: { text: string; warning?: boolean }[] = [];
  const outcome = await deliverIconExport([{ filename: "file.svg", request: {} }, { filename: "copy.svg", request: { delivery: "clipboard" } }], {
    owner: "shooting", locale: () => "en",
    render: async request => ({ dataUrl: request.format === "png" ? "data:image/png;base64,cG5n" : "data:image/svg+xml,%3Csvg%2F%3E", svgMarkup: "<svg/>", diagnostics: [{ code: "native-bore-fallback" as const }] }),
    download: () => {}, copy: async () => { throw Error("clipboard unavailable"); }, yieldToHost: async () => {},
    announce: (text, state, warning) => { if (state === "failed") notices.push({ text, warning }); },
  });
  expect(outcome).toBe("failed"); expect(notices).toHaveLength(1); expect(notices[0]!.warning).toBe(true);
  expect(notices[0]!.text).toContain("analytic approximation");
});
