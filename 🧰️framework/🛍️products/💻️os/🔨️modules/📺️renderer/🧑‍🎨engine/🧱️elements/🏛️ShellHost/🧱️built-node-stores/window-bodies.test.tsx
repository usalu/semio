/** 🎯 A window body that changes (a selection republishes the model and results scenes) reloads its store and re-renders the mounted body only: the shell state record keeps its identity, so nothing that reads it renders. */
import { act, render } from "@testing-library/react";
import { type BuiltNode, pendingWindowUiNode } from "@semio-tech/framework";
import * as React from "react";
import { describe, expect, it } from "vitest";
import { useUiDocumentRevision, type UiDocumentStore } from "../../📃️UiDocumentStore/🟦️.tsx";
import type { WindowUiHeadV1 } from "../../🐚️Shell/🗃️state-shapes/🟦️.ts";
import { createBuiltNodeStoreCacheV1, publishWindowBodiesV1, windowUiHeadsV1 } from "./🟦️.ts";

const renders = { shell: 0, body: 0 };
const body = (text: string, activity: BuiltNode["activity"] = "idle"): BuiltNode => ({ ...pendingWindowUiNode(), activity, component: { type: "text", value: text, emphasize: null } as BuiltNode["component"] });

const Body: React.FC<{ readonly store: UiDocumentStore }> = ({ store }) => {
  const revision = useUiDocumentRevision(store);
  renders.body++;
  return <i data-revision={String(revision)} />;
};

const Shell: React.FC<{ readonly heads: Readonly<Record<string, WindowUiHeadV1>> }> = ({ heads }) => {
  renders.shell++;
  return <>{Object.entries(heads).map(([id, head]) => <section key={id} data-activity={head.activity ?? ""}><Body store={head.store} /></section>)}</>;
};

describe("window body publication", () => {
  it("renders the body, never the shell, when only a body changes", () => {
    const cache = createBuiltNodeStoreCacheV1();
    const bodies = (text: string) => [["fem3d-model", body(text)], ["fem3d-results", body(text)]] as const;
    let heads: Readonly<Record<string, WindowUiHeadV1>> = {};
    const publish = (entries: ReturnType<typeof bodies>) => { publishWindowBodiesV1(cache, entries); heads = windowUiHeadsV1(cache, heads, entries); };
    publish(bodies("one"));
    const first = heads;
    const view = render(<Shell heads={heads} />);
    renders.shell = 0; renders.body = 0;
    act(() => publish(bodies("two")));
    expect(heads).toBe(first);
    view.rerender(<Shell heads={heads} />);
    expect(renders.shell).toBe(1);
    expect(renders.body).toBe(2 + 2);
    renders.shell = 0; renders.body = 0;
    act(() => publish(bodies("two")));
    expect(heads).toBe(first);
    expect(renders.shell + renders.body).toBe(0);
  });

  it("moves the record only when a window gains its store or its activity changes", () => {
    const cache = createBuiltNodeStoreCacheV1();
    const idle = [["w", body("x")]] as const;
    publishWindowBodiesV1(cache, idle);
    const first = windowUiHeadsV1(cache, {}, idle);
    const busy = [["w", body("x", "busy")]] as const;
    publishWindowBodiesV1(cache, busy);
    const second = windowUiHeadsV1(cache, first, busy);
    expect(second).not.toBe(first);
    expect(second.w!.store).toBe(first.w!.store);
    expect(second.w!.activity).toBe("busy");
    const kept = [["w", undefined]] as const;
    publishWindowBodiesV1(cache, kept);
    expect(windowUiHeadsV1(cache, second, kept)).toBe(second);
    const gained = [["w", undefined], ["v", undefined]] as const;
    publishWindowBodiesV1(cache, gained);
    expect(Object.keys(windowUiHeadsV1(cache, second, gained))).toEqual(["w", "v"]);
  });
});
