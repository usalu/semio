import { scopeContributionsJson, type PluginManifest } from "@semio-tech/framework";
/** 🩺 Window-fault classification conformance against the SAME language-neutral vector fixture the
 * Rust plugin runtime decodes (`🔌️plugin/🩺️runtime-fault-vectors.json`), with strict Ajv as the
 * independent oracle for actual BrowserFault wire values, and the outcomes of the contributions publisher. */

import Ajv from "ajv";
import { describe, expect, it } from "vitest";
import { classifyWindowFault, liveInstanceWindowFaultV1, WINDOW_FAULT_ATTRIBUTE, windowFaultFromError } from "../../🧱️elements/🏛️ShellHost/🩺️fault/🟦️.ts";
import retiredInstanceFaults from "../../🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🪦️retired-instance-fault/🔣️.json";
import { isPluginInstanceRetiredV1, markPluginInstanceRetiredV1 } from "../../🧱️elements/🔌️PluginRuntime/🟦️.tsx";
import { contributionCommandArgumentsV1 } from "../../🧱️elements/🛠️ShellHelpers/🧩️contributions/📨️command/🟦️.ts";
import { createContributionsPublisher } from "../../🧱️elements/🛠️ShellHelpers/🧩️contributions/🟦️.ts";
import browserSchema from "@semio-tech/framework-plugin/browser-bundle/schema.json";
import faultVectors from "@semio-tech/framework-plugin/runtime-fault-vectors.json";
import panelHostingSource from "../../🧱️elements/🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🟦️.tsx?raw";
import contributionsRefreshSource from "../../🧱️elements/🏛️ShellHost/🔁️contributions-refresh/🟦️.ts?raw";
import uiBundleSource from "../../../../../../../🔨️modules/🖱️ui/🌐️i18n/⚙️configuration/🟦️.ts?raw";

const shellTreeSource = Object.values(import.meta.glob<string>(["../../🧱️elements/🏛️ShellHost/🟦️.tsx", "../../🧱️elements/🏛️ShellHost/**/🟦️.ts", "../../🧱️elements/🏛️ShellHost/**/🟦️.tsx", "!../../🧱️elements/🏛️ShellHost/🧪️tests/**"], { query: "?raw", import: "default", eager: true })).join("\n");

type FaultVector = { readonly variant: string; readonly code: string; readonly class: string; readonly detail: string };
type ClassificationCase = { readonly id: string; readonly code?: string; readonly supervisor?: string; readonly class: string };

const message = (scope: string, vector: FaultVector, instance: number, elapsed: string): string =>
  faultVectors.messageTemplate
    .replace("{scope}", scope)
    .replace("{instance}", String(instance))
    .replace("{detail}", vector.detail)
    .replace("{variant}", vector.variant)
    .replace("{elapsed}", elapsed)
    .replace("{ceilingUs}", String(faultVectors.ceilingUs));

describe("window fault discriminators", () => {
  it("accepts the shared fixture under a strict independent schema oracle and rejects adversarial shapes", () => {
    const ajv = new Ajv({ strict: true, allErrors: true }).addSchema(browserSchema);
    const validate = ajv.getSchema(`${browserSchema.$id}#/$defs/BrowserFault`)!;
    for (const vector of faultVectors.vectors as readonly FaultVector[]) {
      const wire = { origin: "plugin", code: vector.code, severity: "error", message: message("live", vector, 7, "12345us"), scope: { instance: 7 }, retryable: false };
      expect(validate(wire), JSON.stringify(validate.errors)).toBe(true);
      expect(windowFaultFromError(wire).class).toBe(vector.class);
      for (const malformed of [{ ...wire, retryable: "false" }, { ...wire, code: "INVALID.CODE" }, { ...wire, extra: true }]) expect(validate(malformed)).toBe(false);
    }
  });

  it("classifies every declared runtime fault code exactly as the fixture says, for both cleanup scopes", () => {
    expect(faultVectors.vectors.length).toBe(18);
    for (const vector of faultVectors.vectors as readonly FaultVector[]) {
      expect(classifyWindowFault(vector.code), vector.variant).toBe(vector.class);
      for (const scope of faultVectors.scopes) {
        const wire = { origin: "plugin", code: vector.code, severity: "error", message: message(scope, vector, 7, "12345us") };
        const fault = windowFaultFromError(wire);
        expect(fault.class, `${scope}:${vector.variant}`).toBe(vector.class);
        expect(fault.code).toBe(vector.code);
        expect(fault.origin).toBe("plugin");
        expect(fault.message).toContain(`instance 7`);
        expect(fault.message).toContain(`[${vector.variant}]`);
        expect(fault.message).toContain(`(elapsed 12345us, ceiling ${faultVectors.ceilingUs}us)`);
        expect(windowFaultFromError({ ...wire, message: message(scope, vector, 7, "unmeasured") }).class).toBe(vector.class);
      }
    }
  });

  it("resolves the three named discriminators the empty-window taxonomy asked for", () => {
    expect(classifyWindowFault("plugin.internal.abi-mismatch")).toBe("abi-mismatch");
    expect(classifyWindowFault("plugin.internal.interactive-ceiling")).toBe("interactive-ceiling");
    expect(classifyWindowFault("plugin.internal.clock")).toBe("clock");
    expect(classifyWindowFault("plugin.internal.clock-regression")).toBe("clock");
  });

  it("applies the fixture's supervisor and non-plugin classification cases", () => {
    for (const row of faultVectors.classifications as readonly ClassificationCase[]) {
      expect(classifyWindowFault(row.code, row.supervisor), row.id).toBe(row.class);
    }
  });

  it("recovers the code from a nested fault, an Error, and an unstructured rejection", () => {
    expect(windowFaultFromError({ fault: { origin: "plugin", code: "plugin.internal.abi-mismatch", message: "trapped" }, message: "trapped" }).class).toBe("abi-mismatch");
    expect(windowFaultFromError(new Error("plain failure"))).toEqual({ class: "unknown", code: undefined, origin: undefined, message: "plain failure" });
    expect(windowFaultFromError("boom").message).toBe("boom");
    expect(windowFaultFromError({ code: "plugin.internal.zero-progress", message: "stalled" }, "crashed").class).toBe("install-failed");
  });

  it("keeps the DOM contract a catalog smoke reads wired into the live shell", () => {
    expect(WINDOW_FAULT_ATTRIBUTE).toBe("data-semio-window-fault");
    const shell = shellTreeSource;
    expect(shell).toContain(`${WINDOW_FAULT_ATTRIBUTE}={fault.class}`);
    expect(shell).toContain('role="alert" aria-live="assertive"');
    expect(shell).toContain("refreshUi(current).catch((renderError) => reportRefreshFault(current.pluginId, renderError))");
    expect(shell).toContain("liveInstanceWindowFaultV1(error, pluginSupervisorByIdRef.current[pluginId], isPluginInstanceRetiredV1)");
    expect(shell).toContain("liveInstanceWindowFaultV1(renderError, pluginSupervisorByIdRef.current[activeSpawned.pluginId], isPluginInstanceRetiredV1)");
    expect(shell).toContain("liveInstanceWindowFaultV1(commandError, pluginSupervisorByIdRef.current[session.pluginId], isPluginInstanceRetiredV1)");
    for (const key of ["ui.windowFault.abiMismatch", "ui.windowFault.interactiveCeiling", "ui.windowFault.clock", "ui.windowFault.pluginInternal", "ui.windowFault.installFailed", "ui.windowFault.unknown"]) expect(shell).toContain(key);
  });

  it("carries a distinct English and German label for every class, with no default language", () => {
    const bundles = uiBundleSource;
    const windowFaultBlocks = [...bundles.matchAll(/windowFault: \{([\s\S]*?)\n  \},/g)].map((match) => match[1]!);
    expect(windowFaultBlocks.length).toBe(2);
    const [de, en] = windowFaultBlocks;
    for (const key of ["title", "abiMismatch", "interactiveCeiling", "clock", "pluginInternal", "installFailed", "unknown"]) {
      expect(de, `de:${key}`).toContain(`${key}: {`);
      expect(en, `en:${key}`).toContain(`${key}: {`);
    }
    expect(de).not.toEqual(en);
  });
});

type RetiredFaultRowV1 = { readonly name: string; readonly failure: { readonly kind: "marked" | "error" | "wire"; readonly message: string; readonly origin?: string; readonly code?: string }; readonly fault: string | null };

describe("retired instance faults", () => {
  const rows = (retiredInstanceFaults as { readonly rows: readonly RetiredFaultRowV1[] }).rows;
  const failure = (row: RetiredFaultRowV1): unknown =>
    row.failure.kind === "marked" ? markPluginInstanceRetiredV1(new Error(row.failure.message)) : row.failure.kind === "error" ? new Error(row.failure.message) : { origin: row.failure.origin, code: row.failure.code, severity: "error", message: row.failure.message };

  it("accepts the neutral corpus under a strict independent schema oracle and rejects adversarial shapes", () => {
    const ajv = new Ajv({ strict: true, allErrors: true }).addSchema(browserSchema);
    const validate = ajv.getSchema(`${browserSchema.$id}#/$defs/BrowserFault`)!;
    for (const row of rows.filter((row) => row.failure.kind === "wire")) {
      const wire = { origin: row.failure.origin, code: row.failure.code, severity: "error", message: row.failure.message, scope: {}, retryable: false };
      expect(validate(wire), JSON.stringify(validate.errors)).toBe(true);
      expect(validate({ ...wire, code: "INVALID.CODE" })).toBe(false);
      expect(validate({ ...wire, retryable: "false" })).toBe(false);
      expect(validate({ ...wire, extra: true })).toBe(false);
      expect(windowFaultFromError(wire).class).toBe(row.fault);
    }
    expect(new Set(rows.map((row) => row.name)).size).toBe(rows.length);
    expect(rows.some((row) => row.fault === null) && rows.some((row) => row.fault !== null)).toBe(true);
  });

  it("raises no window fault for a pass whose instance was retired under it, and the classified fault for every other failure", () => {
    for (const row of rows) {
      const fault = liveInstanceWindowFaultV1(failure(row), undefined, isPluginInstanceRetiredV1);
      expect(fault === null ? null : fault.class, row.name).toBe(row.fault);
      if (fault !== null) expect(fault.message, row.name).toBe(row.failure.message);
    }
  });

  it("keeps a crashed supervisor's install fault for a live instance", () => {
    const live = rows.find((row) => row.fault !== null && row.failure.kind === "error")!;
    expect(liveInstanceWindowFaultV1(failure(live), "crashed", isPluginInstanceRetiredV1)?.class).toBe("install-failed");
  });
});

describe("pending window body", () => {
  it("a window whose UI has not arrived renders its pending node, never an empty body", () => {
    expect(shellTreeSource).not.toMatch(/Object\.keys\(windowUiByWindowId\)\.length === 0 && currentBrowserActorUi === undefined\) return \[\]/);
    expect(panelHostingSource).toMatch(/windowUiByWindowId\[kind\.id\]\?\.store \?\? builtNodeStoreFor\(`window-pending:\$\{kind\.id\}`, PENDING_WINDOW_UI_NODE\)/);
    expect(panelHostingSource).toMatch(/windowUiByWindowId\[instance\.id\]\?\.store \?\? builtNodeStoreFor\(`window-pending:\$\{instance\.id\}`, PENDING_WINDOW_UI_NODE\)/);
    expect(contributionsRefreshSource).toMatch(/publishWindowBodiesV1\(builtNodeStoreCacheRef\.current, layoutSeedKey, appliedBodies\)/);
  });
});


describe("scopeContributionsJson", () => {
  const manifest = (topic: string, payload: unknown): Pick<PluginManifest, "topicContributions"> =>
    ({ topicContributions: [{ topic, payload }] });
  const loaded = [
    { pluginId: "procedural", manifest: manifest("flow.extension", { operators: [{ kind: "procedural.example" }] }) },
    { pluginId: "flow-extension-brep", manifest: manifest("flow.extension", { operators: [{ kind: "brep.solid.extrude" }, { kind: "brep.curve.polygon" }] }) },
    { pluginId: "flow-extension-bim", manifest: manifest("flow.extension", { operators: [{ kind: "bim.wall" }] }) },
    { pluginId: "gis", manifest: manifest("stdio.artifact-catalog.v1", { catalogJson: "x".repeat(64) }) },
  ];
  it("forwards every contribution of a consumed topic and none of an unconsumed one", () => {
    const scoped = JSON.parse(scopeContributionsJson(loaded, "flow", ["flow.extension"])) as { pluginId: string }[];
    expect(scoped.map((entry) => entry.pluginId)).toEqual(["procedural", "flow-extension-brep", "flow-extension-bim"]);
  });

  it("an empty loaded table serializes as [] and that payload is not installable", async () => {
    const json = scopeContributionsJson([], "procedural", ["flow.extension"]);
    expect(json).toBe("[]");
    const installed: string[] = [];
    const publisher = createContributionsPublisher({
      registryGeneration: () => "fixture",
      buildPack: () => json,
      install: async (_session, pack) => { installed.push(pack); },
    });
    expect(await publisher.publish({ pluginId: "procedural", appId: "procedural-editor", instanceId: 1, consumedTopics: ["flow.extension"] }, undefined)).toEqual({ status: "empty" });
    expect(installed).toEqual([]);
    expect(publisher.installedFor({ pluginId: "procedural", instanceId: 1 })).toBeNull();
  });
});

describe("contributions pack crossing", () => {
  it("the live shell routes the scoped contribution data through one app command", () => {
    expect(shellTreeSource).not.toContain("publicInvocationStringPages");
    expect(shellTreeSource).not.toContain("resolveDocumentOperatorKinds");
    expect(shellTreeSource).not.toContain("exampleArtifactSources");
    expect(shellTreeSource).not.toContain("readDocumentOperatorScope");
    expect(contributionsRefreshSource).toContain("scopeContributionsJson(loadedForScope, receiver === undefined ? session.pluginId : programPluginIdV1(receiver), session.consumedTopics)");
    expect(contributionsRefreshSource).toContain("appCommandInvocation(session.pluginId, targetApp, command.id, args)");
    expect(contributionsRefreshSource).toContain("handle.handleCommandInvocation(session.instanceId, invocation, environment.targetViewState)");
    expect(contributionCommandArgumentsV1({ id: "setContributions", args: ["json", "page", "pageCount"] }, "[]")).toEqual({ json: "[]", page: 0, pageCount: 1 });
    expect(contributionsRefreshSource).toContain("if (!isPluginInstanceRetiredV1(error)) throw error;");
  });
});
