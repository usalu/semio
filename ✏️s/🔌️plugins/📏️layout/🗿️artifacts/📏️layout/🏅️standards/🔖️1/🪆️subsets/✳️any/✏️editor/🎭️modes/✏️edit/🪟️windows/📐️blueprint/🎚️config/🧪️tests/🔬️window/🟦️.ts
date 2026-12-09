import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import { applyPatch } from "fast-json-patch";
import { applyLayoutWindowConfigMutation, type LayoutWindowConfig, type LayoutWindowConfigMutation } from "../../🧬️schema/🟦️.ts";
import { applyLayoutPreviewWindowConfigMutation } from "../../../../👁️preview/🎚️config/🧬️schema/🟦️.ts";
import { applyLayoutWindowTransientMutation, type LayoutWindowTransient, type LayoutWindowTransientMutation } from "../../../🫧️transient/🧬️schema/🟦️.ts";

type WindowInstance = { id: string; windowKindId: string };
type Fixture = {
  document: unknown;
  windowInstances: WindowInstance[];
  baseConfig: LayoutWindowConfig;
  baseTransient: LayoutWindowTransient;
  basePreviewConfig: unknown;
  expectedConfigs: Record<string, unknown>;
  absorb: { first: Record<string, unknown>; second: Record<string, unknown>; absorbed: Record<string, unknown> }[];
  configMutations: { windowId: string; windowKindId: string; mutation: LayoutWindowConfigMutation }[];
  transientMutations: { windowId: string; windowKindId: string; mutation: LayoutWindowTransientMutation }[];
  rejections: { windowId: string; claimedWindowKindId: string; code: string }[];
};

const here = fileURLToPath(new URL(".", import.meta.url));
const readJson = (path: string): any => JSON.parse(readFileSync(path, "utf8"));
const fixture = readJson(`${here}/../🧫️fixtures/🔬️window/🔣️.json`) as Fixture;
const configSchema = readJson(`${here}/../../🧬️schema/🔣️.json`);
const previewSchema = readJson(`${here}/../../../../👁️preview/🎚️config/🧬️schema/🔣️.json`);
const transientSchema = readJson(`${here}/../../../🫧️transient/🧬️schema/🔣️.json`);

const target = (instances: WindowInstance[], id: string, expectedKind: string): void => {
  const instance = instances.find((candidate) => candidate.id === id);
  if (!instance) throw new Error("layout-window-stale");
  if (instance.windowKindId !== expectedKind) throw new Error("layout-window-kind-mismatch");
};

export function testLayoutWindowOwnershipOracle(): void {
  const ajv = semioSchemaAjvV1({ allErrors: true });
  assert(ajv.compile(configSchema)(fixture.baseConfig));
  const validateUpdate = ajv.getSchema("layout.windowconfig#/$defs/Update");
  assert(validateUpdate);
  assert(ajv.compile(previewSchema)(fixture.basePreviewConfig));
  const validatePreviewUpdate = ajv.getSchema("layout.preview-windowconfig#/$defs/Update");
  assert(validatePreviewUpdate);
  assert(ajv.compile(transientSchema)(fixture.baseTransient));
  const documentBytes = JSON.stringify(fixture.document);
  const configs: Record<string, LayoutWindowConfig> = {};
  const configOracle: Record<string, LayoutWindowConfig> = {};
  for (const row of fixture.configMutations) {
    const preview = row.windowKindId === "layout-preview";
    const validate = preview ? validatePreviewUpdate : validateUpdate;
    assert(validate(row.mutation), JSON.stringify(validate.errors));
    target(fixture.windowInstances, row.windowId, row.windowKindId);
    const base = (preview ? fixture.basePreviewConfig : fixture.baseConfig) as LayoutWindowConfig;
    configs[row.windowId] = (preview ? applyLayoutPreviewWindowConfigMutation : applyLayoutWindowConfigMutation)(configs[row.windowId] ?? base, row.mutation as never) as LayoutWindowConfig;
    const changes = Object.entries(row.mutation.patch).flatMap(([field, value]) =>
      value == null ? [] : [{ op: "replace" as const, path: `/${field}`, value }]);
    configOracle[row.windowId] = applyPatch(structuredClone(configOracle[row.windowId] ?? base), changes, true, false).newDocument;
  }
  assert.deepEqual(configs, configOracle);
  assert.deepEqual(configs, fixture.expectedConfigs);
  for (const row of fixture.absorb) {
    assert.deepEqual({ ...row.first, ...row.second }, row.absorbed);
  }
  assert.notDeepEqual(configs["layout-left"].camera, configs["layout-right"].camera);
  const transients: Record<string, LayoutWindowTransient> = {};
  const transientOracle: Record<string, LayoutWindowTransient> = {};
  const validateTransient = ajv.compile(transientSchema);
  for (const row of fixture.transientMutations) {
    assert(validateTransient(row.mutation.transient), JSON.stringify(validateTransient.errors));
    target(fixture.windowInstances, row.windowId, row.windowKindId);
    transients[row.windowId] = applyLayoutWindowTransientMutation(transients[row.windowId] ?? fixture.baseTransient, row.mutation);
    transientOracle[row.windowId] = applyPatch(structuredClone(transientOracle[row.windowId] ?? fixture.baseTransient), [{ op: "replace", path: "", value: row.mutation.transient }], false, false).newDocument;
  }
  assert.deepEqual(transients, transientOracle);
  assert.deepEqual(JSON.parse(JSON.stringify(configs)), configs);
  assert.deepEqual({} as Record<string, LayoutWindowTransient>, {});
  assert.equal(JSON.stringify(fixture.document), documentBytes);
  for (const rejection of fixture.rejections) assert.throws(() => target(fixture.windowInstances, rejection.windowId, rejection.claimedWindowKindId), new RegExp(rejection.code));
}

testLayoutWindowOwnershipOracle();
