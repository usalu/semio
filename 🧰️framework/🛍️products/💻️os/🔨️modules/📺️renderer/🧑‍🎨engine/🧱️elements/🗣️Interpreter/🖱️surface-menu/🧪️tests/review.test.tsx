import Ajv from "ajv";
import { render, screen, fireEvent, renderHook, act, waitFor } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { createElement, type ReactNode } from "react";
import { WindowInstanceIdContext } from "../../🌉️scene-host-contract/🟦️.ts";
import { useReviewMenu } from "../review.ts";
import fixture from "./review.json";

it("validates the neutral menu fixture independently", () => {
 expect(new Ajv().validate({ type: "object", required: ["kinds", "surface", "window", "controller", "entry"], properties: { kinds: { type: "array", items: { enum: ["diffView", "eventFeed", "graphTimeline"] }, minItems: 3, maxItems: 3, uniqueItems: true }, surface: { type: "string", minLength: 1 }, window: { type: "string", minLength: 1 }, controller: { type: "string", minLength: 1 }, entry: { type: "string", minLength: 1 } }, additionalProperties: false }, fixture)).toBe(true);
});

it.each(fixture.kinds)("routes %s to its own surface and controller", async kind => {
 const request = vi.fn(async () => [{ id:"open", action:"open", label:"Open" }]);
 const action = vi.fn();
 const wrapper = ({children}:{children:ReactNode}) => createElement(WindowInstanceIdContext.Provider,{value:fixture.window},children);
 const node = { surfaceId:fixture.surface, controllerId:fixture.controller, [kind]: {} };
 const {result} = renderHook(() => useReviewMenu(kind as "diffView" | "eventFeed" | "graphTimeline", {node,onAction:action,requestContextMenu:request} as never),{wrapper});
 const event={currentTarget:document.body.appendChild(document.createElement("div")),defaultPrevented:false,preventDefault:vi.fn(),stopPropagation:vi.fn(),clientX:12,clientY:34};
 act(() => result.current.trigger(kind === "eventFeed" ? fixture.entry : undefined).onContextMenu!(event as never));
 await waitFor(() => expect(result.current.controller.open).toBe(true));
 expect(request).toHaveBeenCalledWith(expect.objectContaining({menu:{id:kind,args:null},surface:expect.objectContaining({surfaceId:fixture.surface,kind}),windowInstanceId:fixture.window,point:{x:12,y:34}}));
 if(kind === "eventFeed") expect(request.mock.calls[0]![0].surface.hits).toEqual([{domain:"entry",id:fixture.entry}]);
 act(() => result.current.controller.items[0]!.onSelect?.());
 expect(action).toHaveBeenCalledWith(expect.objectContaining({controllerId:fixture.controller,action:"open"}));
});


it("does not show an old menu after the surface changes", async () => {
 let finish!: (value: readonly never[]) => void;
 const request = () => new Promise<readonly never[]>(resolve => { finish = resolve; });
 const node = { surfaceId: "old", controllerId: "controller", diffView: {} };
 const { result, rerender } = renderHook(({ surface }) => useReviewMenu("diffView", { node: { ...node, surfaceId: surface }, onAction: () => {}, requestContextMenu: request } as never), { initialProps: { surface: "old" } });
 act(() => result.current.trigger().onContextMenu!({ currentTarget: document.body.appendChild(document.createElement("div")), defaultPrevented: false, preventDefault() {}, stopPropagation() {}, clientX: 1, clientY: 2 } as never));
 rerender({ surface: "new" });
 await act(async () => { finish([{ id: "old", label: "Old" }] as never); await Promise.resolve(); });
 expect(result.current.controller.open).toBe(false);
});


it("does not dispatch a menu action after the surface changes", async () => {
 const action = vi.fn();
 const request = async () => [{ id: "old", action: "open", label: "Open" }];
 const { result, rerender } = renderHook(({ surface }) => useReviewMenu("diffView", { node: { surfaceId: surface, controllerId: "controller", diffView: {} }, onAction: action, requestContextMenu: request } as never), { initialProps: { surface: "old" } });
 act(() => result.current.trigger().onContextMenu!({ currentTarget: document.body.appendChild(document.createElement("div")), defaultPrevented: false, preventDefault() {}, stopPropagation() {}, clientX: 1, clientY: 2 } as never));
 await waitFor(() => expect(result.current.controller.open).toBe(true));
 const item = result.current.controller.items[0]!;
 rerender({ surface: "new" });
 act(() => item.onSelect?.());
 expect(action).not.toHaveBeenCalled();
});


it("opens and dispatches a real event-feed entry menu", async () => {
 const { EventFeedHost } = await import("../../../📡️EventFeedHost/🟦️.tsx");
 const request = vi.fn(async () => [{ id: "open", action: "open", label: "Open" }]);
 const onAction = vi.fn();
 const node = { surfaceId: fixture.surface, controllerId: fixture.controller, eventFeed: { entriesJson: JSON.stringify([{ id: fixture.entry, title: "First", iconId: "info", timestampMs: 1 }]), follow: false } };
 render(createElement(WindowInstanceIdContext.Provider, { value: fixture.window }, createElement(EventFeedHost, { node, onAction, requestContextMenu: request } as never)));
 fireEvent.contextMenu(screen.getByText("First"), { clientX: 12, clientY: 34 });
 const item = await screen.findByRole("menuitem", { name: /Open/i });
 expect(request).toHaveBeenCalledWith(expect.objectContaining({ surface: expect.objectContaining({ kind: "eventFeed", hits: [{ domain: "entry", id: fixture.entry }] }), windowInstanceId: fixture.window }));
 fireEvent.click(item);
 expect(onAction).toHaveBeenCalledWith(expect.objectContaining({ controllerId: fixture.controller, action: "open" }));
});
