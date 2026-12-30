import { expect,test } from "bun:test";
import { InteractionCommands } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎚️interaction-commands/🟦️.ts";
import { decodePackValue } from "../../../../../../../🧰️framework/🔨️modules/🎁️packs/🟦️.ts";
import { parseResolvedPluginViewState, windowViewContext } from "../../../../../../../🧰️framework/🔨️modules/🛂️manifest/👁️view-state-and-public-invocation/🟦️.ts";
import { ownedCallerViewContextV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📨️program-invocation/🟦️.ts";
import vectors from "./bim-caller-focus.vectors.json";
import stale from "./bim-focus-wire-stale.vectors.json";
import { createBrowserActorAppCommandRequestV1 } from "../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🎛️command/🟦️.ts";
import { decodeAppCommand } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts";
import { BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION } from "@semio-tech/framework/browser-bundle/action-handoff";

for(const row of vectors) test(row.name+" in the packed Sheet command",async()=>{
 const roster=[
  {id:"plan-a",windowKindId:"plan"},
  {id:"plan-b",windowKindId:"plan"},
  {id:"sheet",windowKindId:"sheet"},
 ];
 const retained={locale:"en",terminology:"native",windowInstances:roster,...row.actual===null?{}:{recentWindowIds:row.actual}} as const;
 const caller={locale:"en",terminology:"native",recentWindowIds:row.caller} as const;
 const projected=ownedCallerViewContextV1(caller,retained,null,["other"]);
 expect(projected).not.toBeNull();
 const addressed=windowViewContext(projected!,"sheet");
 expect(addressed).toBeDefined();
 const input=Uint8Array.of(10,20,30);
 let packed:readonly number[]|undefined;
 const ledger={
  nextSeq:()=>4,
  send:async (frame:{Command:{seq:number;command:readonly number[];view_state:readonly number[]}})=>{
   expect(frame.Command.seq).toBe(4);
   expect(frame.Command.command).toEqual([...input]);
   packed=frame.Command.view_state;
   return [];
  },
 } as unknown as ConstructorParameters<typeof InteractionCommands>[0];
 await new InteractionCommands(ledger,"bim").command(input,addressed);
 const received=decodePackValue(Uint8Array.from(packed!)) as Record<string,unknown>;
 expect(received.windowId).toBe("sheet");
 expect(received.windowInstances).toEqual(roster);
 expect(received.recentWindowIds??null).toEqual(row.expected);
 expect(Object.hasOwn(received,"recent_window_ids")).toBe(false);
 expect(Object.hasOwn(received,"recentWindowIds")).toBe(row.expected!==null);
});

for (const row of stale) test(row.name + " at both packed command boundaries", async () => {
 const view = { locale: "en", terminology: "native", ...(row.roster === null ? {} : { windowInstances: row.roster.map(id => ({ id, windowKindId: id === "sheet" ? "sheet" : "plan" })) }), ...(row.recent === null ? {} : { recentWindowIds: row.recent }) };
 let packed: readonly number[] = [];
 const ledger = { nextSeq: () => 1, send: async (frame: { Command: { view_state: readonly number[] } }) => { packed = frame.Command.view_state; return []; } } as unknown as ConstructorParameters<typeof InteractionCommands>[0];
 await new InteractionCommands(ledger, "bim").command(Uint8Array.of(1), view);
 const direct = decodePackValue(Uint8Array.from(packed)) as Record<string, unknown>;
 const owner = { scope: { spaceId: "space", documentId: "document" }, verifiedSurfaceId: "surface", activationGeneration: "4", instanceId: 0, appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, surfaceRevision: 17, actionSequence: 6 };
 const invocation = { address: { owner: { app: { pluginId: "bim", appId: "bim" } }, commandId: "place" }, arguments: {} };
 const request = createBrowserActorAppCommandRequestV1(owner, invocation, view as never);
 if (request.payload.kind !== "app-command") throw Error("Expected command");
 const command = decodeAppCommand(Uint8Array.from(request.payload.bytes));
 if (!("Command" in command)) throw Error("Expected command frame");
 const actor = decodePackValue(Uint8Array.from(command.Command.view_state)) as Record<string, unknown>;
 for (const received of [direct, actor]) {
   expect(received.recentWindowIds ?? null).toEqual(row.expected);
   expect(Object.hasOwn(received, "recentWindowIds")).toBe(row.recent !== null);
   if ("invalid" in row && row.invalid) expect(() => parseResolvedPluginViewState(received)).toThrow();
 }
 expect(view.recentWindowIds ?? null).toEqual(row.recent);
});

test("malformed roster rows survive encoding while valid IDs scope focus", async () => {
 const view = { locale: "en", terminology: "native", windowInstances: [null, 3, { id: "plan-a", windowKindId: "plan" }], recentWindowIds: ["closed", "plan-a"] };
 let packed: readonly number[] = [];
 const ledger = { nextSeq: () => 1, send: async (frame: { Command: { view_state: readonly number[] } }) => { packed = frame.Command.view_state; return []; } } as unknown as ConstructorParameters<typeof InteractionCommands>[0];
 await new InteractionCommands(ledger, "bim").command(Uint8Array.of(1), view);
 const received = decodePackValue(Uint8Array.from(packed)) as Record<string, unknown>;
 expect(received.recentWindowIds).toEqual(["plan-a"]);
 expect((received.windowInstances as unknown[])[0]).toBeNull();
 expect(() => parseResolvedPluginViewState(received)).toThrow();
});
