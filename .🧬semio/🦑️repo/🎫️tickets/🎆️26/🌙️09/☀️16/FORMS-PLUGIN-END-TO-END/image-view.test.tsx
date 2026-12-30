import { test, expect } from "bun:test";
import { createElement as h } from "react";
import { render, act, cleanup } from "@testing-library/react";
import { ImageView } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🔤️display-views/🟦️.tsx";
import { TreeWindowContext } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🪟️tree-windows/🟦️.ts";
import { LocalDocumentWindowContext } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { UiDocumentStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📃️UiDocumentStore/🟦️.tsx";
import { windowResourceOwner, windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
import fixture from "../../../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🧪️tests/🧫️fixtures/🖼️resource.json";

test("ImageView requests later resource pages and clears on unmount", async () => {
  const source = fixture.prefix + "x".repeat(fixture.repeat) + fixture.suffix;
  const windowId = "fill-resource", nodeKey = "forms-try.resource.image", bodyKey = "forms.play.try";
  const key = `framework.resource.v1.${windowResourceOwner(windowId,nodeKey)}.${windowResourceTextDigest([source])}.${source.length}`;
  const asked: [string,number][] = [];
  const context = { bodyKey, openStates: {}, setOpen() {}, reportWindows() {}, setFormPage(k: string, page: number) { asked.push([k,page]); } };
  const store = new UiDocumentStore(bodyKey);
  const style = { variant:"plain", size:"md", density:"standard", tone:"neutral", emphasis:"regular" };
  const accessibility = { label:null,description:null,live:"off",shortcut:null,hidden:false };
  const node = (id: number, key: string, component: any, children: number[] = []) => ({id,key,component,layout:{kind:"leaf",width:"hug",height:"hug"},style,activity:"idle",disabled:false,transition:null,accessibility,bindings:[],menu:null,children});
  function snapshot(page: number) {
    const text=source.slice((page-1)*131072,page*131072), pageKey=`${key}.${page}`;
    const chunks: string[]=[]; for(let i=0;i<text.length;i+=509)chunks.push(text.slice(i,i+509));
    const leaves=[]; for(let i=0;i<chunks.length;i+=33) { const g=chunks.slice(i,i+33), attrs: Record<string,string>={}; for(let j=1;j<g.length;j++)attrs[String(j).padStart(2,"0")]=g[j]!; leaves.push(node(2+leaves.length,`c${i}`,{type:"text",value:g[0],emphasize:null,dataAttributes:attrs})); }
    const root=node(0,nodeKey,{type:"image",src:pageKey,alt:"Large image",sourceBodyBytes:text.length},[1]);
    const carrier=node(1,pageKey,{type:"container",role:"plain",label:null,description:null,required:null,error:null,defaultOpen:null,dropOverlay:null},leaves.map(x=>x.id));
    return {root,nodes:[root,carrier,...leaves]};
  }
  const first=snapshot(1); store.loadSnapshot({surface:bodyKey,revision:1,root:0,nodes:first.nodes,layoutEpoch:0n} as any);
  const view=(record: any)=>h(LocalDocumentWindowContext.Provider,{value:windowId},h(TreeWindowContext.Provider,{value:context},h(ImageView,{record,store})));
  const mounted=render(view(first.root as any));
  expect(asked).toContainEqual([key,2]);
  const second=snapshot(2);
  await act(async()=>{store.loadSnapshot({surface:bodyKey,revision:2,root:0,nodes:second.nodes,layoutEpoch:0n} as any);mounted.rerender(view(second.root as any));});
  expect(asked).toContainEqual([key,3]);
  expect(mounted.getByRole("progressbar").getAttribute("value")).toBe("262144");
  mounted.unmount();
  expect(asked.at(-1)).toEqual([key,0]);
  cleanup();
});
