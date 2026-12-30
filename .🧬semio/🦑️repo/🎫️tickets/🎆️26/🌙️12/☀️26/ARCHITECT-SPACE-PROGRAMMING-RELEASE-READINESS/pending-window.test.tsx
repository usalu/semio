// @vitest-environment jsdom
import { createElement } from "react";
import { render, cleanup } from "@testing-library/react";
import { expect, it, afterEach, vi } from "vitest";
import { PendingPictureWindowV1, showPendingImportV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🫥️pending-picture/🟦️.tsx";
import { createPendingPicturesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🫥️pending-picture/🟦️.ts";
afterEach(cleanup);
it("mounts a window with no transfers",()=>{const v=render(createElement(PendingPictureWindowV1,{shell:{},owner:{plugin:"p",app:"a",instance:1,window:"w"},locale:"en"},"child"));expect(v.getByText("child")).toBeTruthy()});
it("lists only current document and owner transfers",()=>{const p=createPendingPicturesV1();p.see("one","doc-a");p.begin({owner:"one",name:"a",width:0,height:0,image:null,current:()=>true,cancel:()=>{}});p.begin({owner:"two",name:"b",width:0,height:0,image:null,current:()=>true,cancel:()=>{}});expect(p.visible("one").map(x=>x.name)).toEqual(["a"]);p.see("one","doc-b");expect(p.visible("one")).toEqual([]);expect(p.visible("two").map(x=>x.name)).toEqual(["b"])});

it("decodes the pending file under the transfer current-owner predicate",async()=>{const bytes=new Uint8Array(33),v=new DataView(bytes.buffer);v.setBigUint64(0,0x89504e470d0a1a0an);v.setUint32(8,13);v.setUint32(12,0x49484452);v.setUint32(16,10);v.setUint32(20,5);const image={width:10,height:5,close:vi.fn()};const decode=vi.fn(async()=>image);vi.stubGlobal("createImageBitmap",decode);const file={type:"image/png",name:"a.png",size:bytes.length,slice:()=>({arrayBuffer:async()=>bytes.buffer})};const pending=showPendingImportV1({shell:{},owner:{plugin:"p",app:"a",instance:1,window:"w"},file:file as File,current:()=>true,cancel:()=>{}});try{expect(await pending.ready).toBe(true);expect(decode).toHaveBeenCalledOnce()}finally{pending.drop();vi.unstubAllGlobals()}});
