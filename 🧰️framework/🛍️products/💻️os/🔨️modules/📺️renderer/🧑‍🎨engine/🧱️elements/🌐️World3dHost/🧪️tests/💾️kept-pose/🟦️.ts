/** 💾️ Laws of the view put back after a reload, on the neutral kept-pose fixture: the pose comes back bit for bit and no fit is owed for the framing it was left in. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { createElement, type ReactNode } from "react";
import { renderHook } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { worldFramedContentV1 } from "../../⏳️fit-arrival/🟦️.ts";
import { useWorldSceneLanes } from "../../🌍️scene-lanes/🟦️.ts";
import { world3dAutoFitKey, world3dAutoFitOwed, type WorldInstanceRecord } from "../../🔭️scene-schema/🟦️.ts";
import { KeptViewDocumentContext, keptViewStorageKeyV1 } from "../../../💾️kept-view/🟦️.ts";
import { WindowInstanceIdContext } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";

type Pose = { position: number[]; target: number[]; up?: number[]; zoom?: number };
const fixture = JSON.parse(readFileSync(resolve(import.meta.dirname, "../../🧫️fixtures/💾️kept-pose.json"), "utf8")) as {
  kept: Pose & { fitRevision: number; framed: string };
  models: Record<"kept" | "other", WorldInstanceRecord[]>;
  placeholder: Pose;
  cases: { name: string; deliveries: { camera: "kept" | "placeholder"; revision: number; model?: "kept" | "other" }[]; pose: "kept"; framed: boolean }[];
};

describe("framed content", () => {
  it("names the shapes on screen whatever order they come in", () => {
    expect(worldFramedContentV1(fixture.models.kept)).toBe(fixture.kept.framed);
    expect(worldFramedContentV1([...fixture.models.kept].reverse())).toBe(fixture.kept.framed);
    expect(worldFramedContentV1(fixture.models.other)).not.toBe(fixture.kept.framed);
    expect(worldFramedContentV1([])).toBeNull();
  });
});

describe.each(fixture.cases)("kept pose: $name", ({ name, deliveries, framed }) => {
  it("is the pose that was left", () => {
    localStorage.setItem(keptViewStorageKeyV1(name), JSON.stringify({ window: fixture.kept }));
    const props = ({ camera, revision, model = "kept" }: (typeof deliveries)[number]) => {
      const { position, target, up, zoom } = fixture[camera];
      return { node: { surfaceId: "surface", controllerId: "controller", world3d: { cameraJson: JSON.stringify({ position, target, up, zoom: zoom ?? 1 }), fitJson: JSON.stringify({ enabled: true, revision }), instancesJson: JSON.stringify(fixture.models[model]) } }, onAction: () => undefined };
    };
    const wrapper = ({ children }: { children: ReactNode }) => createElement(KeptViewDocumentContext.Provider, { value: name }, createElement(WindowInstanceIdContext.Provider, { value: "window" }, children));
    const hook = renderHook((delivery: (typeof deliveries)[number]) => useWorldSceneLanes(props(delivery) as never), { initialProps: deliveries[0]!, wrapper });
    for (const delivery of deliveries.slice(1)) hook.rerender(delivery);
    const { cameraState, autoFitUserMoved, fit } = hook.result.current;
    expect([cameraState.position, cameraState.target, cameraState.up, cameraState.zoom]).toEqual([fixture.kept.position, fixture.kept.target, fixture.kept.up, fixture.kept.zoom]);
    expect(world3dAutoFitOwed("", world3dAutoFitKey(fit!.revision!, "seed", null), autoFitUserMoved)).toBe(framed);
  });
});
