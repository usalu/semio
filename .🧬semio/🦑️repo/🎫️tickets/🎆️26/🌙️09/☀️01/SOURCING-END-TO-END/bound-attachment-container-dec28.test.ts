import { createElement } from "react";
import { afterEach, expect, test } from "vitest";
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { UiDocumentStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📃️UiDocumentStore/🟦️.tsx";
import { UiNodeView } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx";
import { takeBoundFileDropV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛬️file-drop-port/🪪️bound-choice/🟦️.ts";
import fixture from "./bound-attachment-drop-dec28.json";

afterEach(cleanup);

test("the mounted attachment container retains the stock binding and keeps the file out of its intent", () => {
    const store = new UiDocumentStore("sourcing.details");
    const id = "wood-columns-oak-pole-reclaimed";
    const node = {
        id: 1, key: "sourcing-details-attachment", component: {type:"container", role:"plain"},
        layout: { kind:"stack", axis:"vertical", gap:"none", padding:{all:"none"}, align:"stretch", justify:"start", grow:false, wrap:false },
        style: { variant:"plain", size:"md", density:"standard", tone:"neutral", emphasis:"regular" },
        activity: "idle", disabled:false, accessibility:{label:null,description:null,live:"off",shortcut:null,hidden:false},
        bindings: [{trigger:"drop", action:{controllerId:"sourcing", name:"attachFile", version:1}, args:{objectId:id}, capability:null}],
        children: [],
    };
    store.loadSnapshot({surface:"sourcing.details", revision:1, root:1, nodes:[node]} as Parameters<typeof store.loadSnapshot>[0]);
    const intents: Parameters<NonNullable<Parameters<typeof UiNodeView>[0]["context"]["onIntent"]>>[0][] = [];
    const view = render(createElement(UiNodeView, {store, id:1, context:{store, onAction:()=>{}, onIntent:intent=>{intents.push(intent);}}}));
    const target = view.container.querySelector('[data-ui-node-key="sourcing-details-attachment"]')!;
    const file = new File(["fixture"],fixture.file,{type:fixture.MIME});
    expect(fireEvent.drop(target,{dataTransfer:{types:["text/plain"],files:[]}})).toBe(true);
    expect(intents).toHaveLength(0);
    expect(fireEvent.drop(target,{dataTransfer:{types:fixture.types,files:[file]}})).toBe(false);
    expect(intents).toHaveLength(1);
    expect(intents[0].args).toEqual({objectId:id});
    expect(intents[0].input).toBeNull();
    expect(takeBoundFileDropV1(intents[0],fixture.accepted.join(","))).toEqual({kind:"file",file});
});
