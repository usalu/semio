import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

test("inference reads only a current workspace retained result", () => {
  const source = readFileSync(new URL("../🛠️tools-and-resources/🦀️.rs", import.meta.url), "utf8");
  const reader = source.slice(source.indexOf("fn request_cancel_token"), source.indexOf("pub fn register_inference_tools"));
  expect(reader).not.toContain("retained_inference_result(");
  expect(source.match(/read_retained_guest_inference\(workspace, (item|&service\.declared), artifact_id, (arguments\.get\("at"\)|None)\)/g)).toHaveLength(2);
  expect(source.match(/select_inference_service\(/g)).toHaveLength(2);
  expect(reader).toContain("active_request_cancellation_watch(");
  expect(reader).toContain("active_request_cancel_requested(");
  expect(reader).toContain("retained_guest_inferences.read(");
  expect(reader).toContain("bind_artifact_composition_cancellably(");
  expect(reader).toContain("workspace.retained_guest_inferences.read(&source)");
  expect(reader).toContain("guest_inference_source(");
});
