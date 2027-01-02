import qualityNotices from "../🧫️fixtures/quality-notices.json";
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { unzipSync } from "fflate";
import fixture from "./🔣️notice.json";
import clipboardOwner from "./🔣️clipboard-owner.json";
import portableNames from "./🔣️portable-names.json";
import { bundleIconExports, deliverIconExport } from "../../📤️export/📬️delivery/🟦️.ts";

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


test("quality notices are localized for each delivered format and clipboard", async () => {
  const svg = '<svg xmlns="http://www.w3.org/2000/svg" width="10mm" height="10mm" viewBox="0 0 10 10"><path d="M0 0 L10 10"/></svg>';
  for (const sample of qualityNotices) for (const locale of ["en", "de"] as const) {
    const label = sample[locale];
    for (const filename of ["front.png", "front.svg", "front.pdf", "front.dxf", "clipboard.svg"]) {
      const notices: string[] = [];
      const outcome = await deliverIconExport([{ filename, request: filename === "clipboard.svg" ? { delivery: "clipboard" } : {} }], {
        owner: "shooting", locale: () => locale,
        render: async request => ({ dataUrl: request.format === "png" ? "data:image/png;base64,cG5n" : "data:image/svg+xml,%3Csvg%2F%3E", svgMarkup: svg, diagnostics: [{ code: sample.code as "native-bore-fallback" | "texture-mask-approximation" }] }),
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


test("exported ZIP keeps each drawing under equivalent Unicode and case folding", () => {
  const encoder = new TextEncoder(), decoder = new TextDecoder();
  const file = bundleIconExports(portableNames.entries.map(({ filename, content }) => ({
    kind: "file", filename, mimeType: "image/svg+xml", bytes: encoder.encode(content),
  })), "en");
  expect(file?.mimeType).toBe("application/zip");
  const archive = unzipSync(file!.bytes);
  expect(Object.keys(archive)).toEqual(portableNames.entries.map(entry => entry.expected));
  for (const { expected, content } of portableNames.entries) expect(decoder.decode(archive[expected])).toBe(content);
});

for (const stage of clipboardOwner.retireDuring) {
  test(`retirement during ${stage} leaves the drawing export without a completion notice`, async () => {
    let current = true;
    let copies = 0;
    const completions: string[] = [];
    const scope = {
      owner: "shooting", locale: () => "en", current: () => current,
      render: async (request: { format?: string }) => {
        if (stage === "render") current = false;
        return request.format === "png" ? { dataUrl: "data:image/png;base64,cG5n" } : { dataUrl: "data:image/svg+xml,%3Csvg%2F%3E", svgMarkup: "<svg/>" };
      },
      download: () => { throw Error("unexpected download"); },
      copy: async () => { copies++; if (stage === "copy") current = false; },
      yieldToHost: async () => {},
      announce: (_: string, status?: string) => { if (status) completions.push(status); },
    };
    const outcome = await deliverIconExport([{ filename: clipboardOwner.file, request: { delivery: "clipboard" } }], scope);
    expect<string>(outcome).toBe(clipboardOwner.outcome);
    expect(completions).toEqual(clipboardOwner.expectedCompletions);
    expect(copies).toBe(stage === "copy" ? 1 : 0);
  });
}


for (const packagingYield of [1, 2]) test(`cancellation at packaging boundary ${packagingYield} prevents bundle delivery`, async () => {
  const scenario = (await import("./🔣️cancel-packaging.json")).default;
  const { cancelIconExport, iconExportJobsSnapshot, iconExportTaskId, iconExportProgressText } = await import("../../📤️export/🟦️.ts");
  let yields = 0, downloads = 0;
  const outcome = await deliverIconExport(scenario.filenames.map(filename => ({ filename, request: {} })), {
    owner: "packaging-test", locale: () => "en",
    render: async () => ({ dataUrl: "data:image/svg+xml,%3Csvg%2F%3E" }),
    download: () => { downloads++; }, copy: async () => {},
    yieldToHost: async () => {
      if (++yields === scenario.filenames.length + packagingYield) {
        const row = iconExportJobsSnapshot().find(job => job.owner === "packaging-test");
        expect(row?.completed).toBe(scenario.filenames.length);
        expect(row?.stage).toBe("packaging");
        expect(iconExportProgressText(row!.completed, row!.total, "en", row!.stage)).toBe("Packaging images");
        expect(iconExportProgressText(row!.completed, row!.total, "de", row!.stage)).toBe("Bilder werden verpackt");
        expect(cancelIconExport(iconExportTaskId(row!.job))).toBe(true);
      }
    },
  });
  expect<string>(outcome).toBe(scenario.outcome);
  expect(downloads).toBe(scenario.downloads);
});


test("cancellation while assembling a PDF prevents delivery", async () => {
  const { cancelIconExport, iconExportJobsSnapshot, iconExportTaskId } = await import("../../📤️export/🟦️.ts");
  let yields = 0, downloads = 0;
  const outcome = await deliverIconExport([{ filename: "front.pdf", request: {} }], {
    owner: "pdf-packaging-test", locale: () => "en",
    render: async () => ({ dataUrl: "data:image/svg+xml,%3Csvg%2F%3E", svgMarkup: `<svg xmlns="http://www.w3.org/2000/svg" width="10mm" height="10mm" viewBox="0 0 10 10">` + Array(100).fill('<path d="M0 0 L10 10"/>').join('') + `</svg>` }),
    download: () => { downloads++; }, copy: async () => {},
    yieldToHost: async () => {
      const row = iconExportJobsSnapshot().find(job => job.owner === "pdf-packaging-test");
      if (row?.stage === "packaging" && ++yields === 2) {
        expect(row.completed).toBe(1);
        expect(cancelIconExport(iconExportTaskId(row.job))).toBe(true);
      }
    },
  });
  expect(outcome).toBe("cancelled");
  expect(downloads).toBe(0);
});


test("render progress reaches the export ledger across single and clipboard renders", async () => {
  const { default: samples } = await import("./🔣️live-progress.json");
  const { iconExportJobsSnapshot } = await import("../../📤️export/🟦️.ts");
  expect(new Ajv().validate({ type: "object", required: ["samples"], properties: { samples: { type: "array", items: { type: "object", required: ["delivery", "renders", "work"], properties: { delivery: { enum: ["file", "clipboard"] }, renders: { type: "array", items: { type: "array", minItems: 2, maxItems: 2, items: { type: "number" } } }, work: { type: "array", items: { type: "number", minimum: 0, maximum: 1 } } }, additionalProperties: false } } }, additionalProperties: false }, samples)).toBe(true);
  for (const sample of samples.samples) {
    const actual: number[] = []; let index = 0;
    const outcome = await deliverIconExport([{ filename: "front.svg", request: sample.delivery === "clipboard" ? { delivery: "clipboard" } : {} }], {
      owner: "live-progress-test", locale: () => "en",
      render: async (request, _signal, progress) => {
        for (let i = 0; i < 3; i++) { const [done, total] = sample.renders[index++]!; progress(done!, total!); actual.push(iconExportJobsSnapshot().find(row => row.owner === "live-progress-test")!.work); }
        return request.format === "png" ? { dataUrl: "data:image/png;base64,cG5n" } : { dataUrl: "data:image/svg+xml,%3Csvg%2F%3E", svgMarkup: "<svg/>" };
      }, download: () => {}, copy: async () => {}, yieldToHost: async () => {},
    });
    expect(outcome).toBe("done"); expect(actual).toEqual(sample.work);
  }
});


test("failed attempts advance work without counting as successful images", async () => {
  const { iconExportJobsSnapshot, subscribeIconExportJobs } = await import("../../📤️export/🟦️.ts");
  const rows: { work: number; completed: number; stage: string }[] = [];
  const stop = subscribeIconExportJobs(() => { const row = iconExportJobsSnapshot().find(row => row.owner === "failure-progress-test"); if (row) rows.push({ work: row.work, completed: row.completed, stage: row.stage }); });
  try {
    const outcome = await deliverIconExport([{ filename: "one.svg", request: { id: 1 } }, { filename: "two.svg", request: { id: 2 } }], {
      owner: "failure-progress-test", locale: () => "en",
      render: async (request, _signal, progress) => { progress(1, 2); if (request.id === 1) throw Error("failed"); return { dataUrl: "data:image/svg+xml,%3Csvg%2F%3E", svgMarkup: "<svg/>" }; },
      download: () => {}, copy: async () => {}, yieldToHost: async () => {},
    });
    expect(outcome).toBe("failed");
    expect(rows).toContainEqual({ work: 1.25, completed: 0, stage: "rendering" });
    expect(rows).toContainEqual({ work: 2, completed: 1, stage: "packaging" });
    expect(rows.map(row => row.work)).toEqual([...rows.map(row => row.work)].sort((a, b) => a - b));
  } finally { stop(); }
});


test("DXF group opacity warning follows successful delivery in both languages", async () => {
  const svg = `<svg width="10mm" height="10mm" viewBox="0 0 10 10"><g opacity="0.5"><rect x="1" y="1" width="5" height="5"/><rect x="3" y="3" width="5" height="5"/></g></svg>`;
  for (const [locale, label] of [["en", "DXF transparency may differ"], ["de", "Die DXF-Transparenz kann"]] as const) {
    for (const filename of ["front.dxf", "front.svg"]) {
      const notices: { text: string; warning?: boolean }[] = [];
      const outcome = await deliverIconExport([{ filename, request: {} }], {
        owner: "opacity-test", locale: () => locale,
        render: async () => ({ dataUrl: "data:image/svg+xml,%3Csvg%2F%3E", svgMarkup: svg }),
        download: () => {}, copy: async () => {}, yieldToHost: async () => {},
        announce: (text, state, warning) => { if (state === "done") notices.push({ text, warning }); },
      });
      expect(outcome).toBe("done");
      expect(notices).toHaveLength(1);
      expect(notices[0]!.text.includes(label)).toBe(filename.endsWith(".dxf"));
      expect(notices[0]!.warning).toBe(filename.endsWith(".dxf") ? true : undefined);
    }
  }
});


test("cancellation while converting a large DXF path prevents delivery", async () => {
  const { cancelIconExport, iconExportJobsSnapshot, iconExportTaskId } = await import("../../📤️export/🟦️.ts");
  let downloads = 0, conversionYield = false;
  const path = "M0,0" + Array(40000).fill("L5,5").join("");
  const outcome = await deliverIconExport([{ filename: "front.dxf", request: {} }], {
    owner: "dxf-conversion-test", locale: () => "en",
    render: async (_request, _signal, progress) => { progress(1, 1); return { dataUrl: "data:image/svg+xml,%3Csvg%2F%3E", svgMarkup: `<svg width="10mm" height="10mm" viewBox="0 0 10 10"><path d="${path}" fill="none" stroke="black"/></svg>` }; },
    download: () => { downloads++; }, copy: async () => {},
    yieldToHost: async () => {
      const row = iconExportJobsSnapshot().find(job => job.owner === "dxf-conversion-test");
      if (row?.stage === "rendering" && row.work >= 0.5) {
        conversionYield = true;
        expect(row.work).toBeLessThan(1);
        expect(cancelIconExport(iconExportTaskId(row.job))).toBe(true);
      }
    },
  });
  expect(outcome).toBe("cancelled");
  expect(conversionYield).toBe(true);
  expect(downloads).toBe(0);
});


test("cancellation during large DXF hatch clipping prevents delivery", async () => {
  const { cancelIconExport, iconExportJobsSnapshot, iconExportTaskId } = await import("../../📤️export/🟦️.ts");
  const path = "M1,1" + Array(10000).fill("L8,1L8,8L1,8L1,1").join("") + "Z";
  let yields = 0, downloads = 0;
  const outcome = await deliverIconExport([{ filename: "section.dxf", request: {} }], {
    owner: "dxf-hatch-test", locale: () => "en",
    render: async (_request, _signal, progress) => { progress(1, 1); return { dataUrl: "data:image/svg+xml,%3Csvg%2F%3E", svgMarkup: `<svg width="10mm" height="10mm" viewBox="0 0 10 10"><path d="${path}"/></svg>` }; },
    download: () => { downloads++; }, copy: async () => {},
    yieldToHost: async () => {
      const row = iconExportJobsSnapshot().find(job => job.owner === "dxf-hatch-test");
      if (row?.stage === "rendering" && ++yields === 100) expect(cancelIconExport(iconExportTaskId(row.job))).toBe(true);
    },
  });
  expect(outcome).toBe("cancelled");
  expect(yields).toBe(100);
  expect(downloads).toBe(0);
});


test("late cancellation of a large DXF export prevents delivery", async () => {
  const { cancelIconExport, iconExportJobsSnapshot, iconExportTaskId } = await import("../../📤️export/🟦️.ts");
  const path = "M1,1" + Array(10000).fill("L8,8L1,1").join("");
  let yields = 0, downloads = 0;
  const outcome = await deliverIconExport([{ filename: "contour.dxf", request: {} }], {
    owner: "dxf-serialization-test", locale: () => "en",
    render: async (_request, _signal, progress) => { progress(1, 1); return { dataUrl: "data:image/svg+xml,%3Csvg%2F%3E", svgMarkup: `<svg width="10mm" height="10mm" viewBox="0 0 10 10"><path d="${path}" fill="none" stroke="black"/></svg>` }; },
    download: () => { downloads++; }, copy: async () => {},
    yieldToHost: async () => {
      const row = iconExportJobsSnapshot().find(job => job.owner === "dxf-serialization-test");
      if (row?.stage === "rendering" && ++yields === 220) expect(cancelIconExport(iconExportTaskId(row.job))).toBe(true);
    },
  });
  expect(outcome).toBe("cancelled");
  expect(yields).toBe(220);
  expect(downloads).toBe(0);
});


test("late progress from a finished render cannot advance the next item", async () => {
  const { runIconExportBatch, iconExportJobsSnapshot } = await import("../../📤️export/🟦️.ts");
  let stale: ((completed: number, total: number) => void) | undefined, rendered = 0;
  const batch = await runIconExportBatch([{filename: "first", request: 1}, {filename: "second", request: 2}], {
    owner: "stale-progress-test", locale: () => "en", yieldToHost: async () => {}, deliver: () => {},
    render: async (_request, _signal, progress) => {
      if (rendered++ === 0) { stale = progress; progress(1, 2); }
      else {
        expect(iconExportJobsSnapshot().find(row => row.owner === "stale-progress-test")!.work).toBe(1);
        stale!(1, 1);
        expect(iconExportJobsSnapshot().find(row => row.owner === "stale-progress-test")!.work).toBe(1);
      }
      return true;
    },
  });
  expect(batch.outcome).toBe("done");
});
