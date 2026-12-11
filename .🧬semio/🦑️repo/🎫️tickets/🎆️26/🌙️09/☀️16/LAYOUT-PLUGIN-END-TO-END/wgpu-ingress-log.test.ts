import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import fixture from "./wgpu-ingress-log.json";

const source = readFileSync(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/📄️retained-document-consumer/🦀️.rs", import.meta.url), "utf8");

test("logs one admitted ingress and reserves fault logs for terminal refusals", () => {
  const block = source.split("UiDocumentIngressStatus::Vacant => {")[1].split("UiDocumentIngressStatus::Pending")[0];
  const decisions = /match engine\.begin_document\([\s\S]+?Ok\(\(\)\) => ([^\n]+)\n\s+Err\(([\s\S]+?)\) => \{\},\n\s+Err[^\n]*\n([\s\S]+?)\n\s+\}/u.exec(block);
  expect(decisions).not.toBeNull();
  const [, accepted, retry, rejected] = decisions!;
  const database = new Database(":memory:");
  try {
    const verify = database.query("SELECT $result = 'ok' AS admitted, $result IN ('StaleGeneration', 'Invalid') AS fault");
    for (const row of fixture.cases) {
      expect(verify.get({ $result: row.result })).toEqual({ admitted: Number(row.admitted), fault: Number(row.fault) });
      const admission = row.result === "ok";
      const logs = admission ? accepted : retry.includes("::" + row.result) ? "" : rejected;
      expect(logs.includes("ui-doc ingress")).toBe(row.admitted);
      expect(logs.includes("UiDocumentFramePhase::Fault") && logs.includes("ui-doc begin refused")).toBe(row.fault);
    }
  } finally {
    database.close();
  }
});

test("formats a frame admission line only when runtime diagnostics are enabled", () => {
  const relative = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪟️winit-app/🎞️frame-generation-and-os-host/🦀️.rs";
  const host = readFileSync(new URL(relative, import.meta.url), "utf8");
  const call = host.indexOf("log_debug(&frame_build_admitted_line(");
  expect(call).toBeGreaterThan(0);
  const guarded = host.slice(host.lastIndexOf("if ", call), call).includes("runtime_diagnostics_enabled() && !live_before");
  const database = new Database(":memory:");
  try {
    const verify = database.query("SELECT $enabled AND $newSession AS logged");
    for (const row of fixture.frameAdmission) {
      expect(verify.get({ $enabled: Number(row.enabled), $newSession: Number(row.newSession) })).toEqual({ logged: Number(row.logged) });
      expect((!guarded || row.enabled) && row.newSession).toBe(row.logged);
    }
  } finally {
    database.close();
  }
});
