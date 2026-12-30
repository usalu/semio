import {createElement} from "react";
import {it,expect} from "vitest";
import {render,fireEvent,cleanup} from "@semio-tech/ui-react/test";
import {InkPreviewView} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🧩️ink-preview/🟦️.tsx";
it("returns focus to the field after keyboard commit",()=>{
 const node={key:"name",type:"field",value:"old",size:12,region:"name",label:"Caption"};
 const ui=render(createElement(InkPreviewView,{node,context:{interactive:true,onInput:()=>{}}}));
 const button=ui.getByRole("button",{name:"Caption"});button.focus();fireEvent.click(button);
 const field=ui.getByRole("textbox",{name:"Caption"});expect(document.activeElement).toBe(field);
 fireEvent.change(field,{target:{value:"new"}});fireEvent.keyDown(field,{key:"Enter"});
 expect(document.activeElement).toBe(ui.getByRole("button",{name:"Caption"}));cleanup();
});

import Ajv from "ajv";
import {computeAccessibleName} from "dom-accessibility-api";
import mediaRegion from "./🧫️media-region.json";
import previewSchema from "../../../../../../../✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🔨️modules/🧩️widgets/👁️preview/🔣️.json";
it("names native media controls in labeled regions",()=>{
 const validate=new Ajv({strict:false}).compile(previewSchema);
 for(const node of mediaRegion.cases){
  expect(validate(node)).toBe(true);
  const ui=render(createElement(InkPreviewView,{node:node as any,context:{interactive:true,assets:mediaRegion.assets,onInput:()=>{}}}));
  const media=ui.container.querySelector(node.media)!;
  expect(computeAccessibleName(media)).toBe(node.label);
  cleanup();
 }
});
