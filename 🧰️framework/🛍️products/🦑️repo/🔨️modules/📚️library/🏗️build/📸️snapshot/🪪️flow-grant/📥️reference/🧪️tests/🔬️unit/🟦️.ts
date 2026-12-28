import { expect, test } from "bun:test";
import schema from "../../../🧬️schema/🔣️.json" with { type: "json" };
import { SNAPSHOT_FLOW_GRANT_ENVIRONMENT_V1, snapshotFlowCallerReferenceV1 } from "../../🟦️.ts";

test("reference exposes the authored environment and rejects invalid identities", () => {
  expect(SNAPSHOT_FLOW_GRANT_ENVIRONMENT_V1).toBe(schema.definitions.policy.const.environment);
  expect(snapshotFlowCallerReferenceV1("relative", undefined, [], "release", "bad")).toBeUndefined();
  const selection = ["repo", "run", "@semio-tech/framework-os-dev:build-local-site-draw-react-release"];
  const holder = "a".repeat(32);
  expect(snapshotFlowCallerReferenceV1("/tmp/cut", "/tmp/workspace", selection, "release", holder)).toEqual({ version: 1, holder, target: selection[2], producer: schema.properties.producer.const });
  expect(snapshotFlowCallerReferenceV1("/tmp/cut", "/tmp/cut", selection, "release", holder)).toBeUndefined();
});
