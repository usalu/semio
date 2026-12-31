import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { test } from "bun:test";
import { createCanvas } from "@napi-rs/canvas";
import { verifyDrawReleaseEntryV1 } from "./🔒️release-pin.mjs";
import { renderedColourBoundsV1 } from "./🎯️pixel-target.mjs";
import { assertKeyboardShapeBoundsV1, assertKeyboardShapePixelsV1, keyboardShapeBoundsV1, keyboardShapeFixtureV1 } from "./🎹️shape-modifiers.mjs";

const translation={x:20,y:30,scaleX:1,scaleY:1,shear:0,rotation:0};
const layersFor=([left,top,right,bottom])=>[{rect:{x:left-translation.x,y:top-translation.y,width:right-left,height:bottom-top},transform:translation}];
const oracle=keyboardShapeFixtureV1.modes;
const bounds=Object.fromEntries(oracle.map(({name,bounds})=>[name,keyboardShapeBoundsV1({layers:layersFor(bounds)})]));
test("the keyboard geometry oracle checks aspect, origin, center, and combined modifiers",()=>{
 assertKeyboardShapeBoundsV1(bounds.free,bounds);
 for(const name of ["square","centered","centered-square"]){
  const broken={...bounds,[name]:bounds.free};
  assert.throws(()=>assertKeyboardShapeBoundsV1(bounds.free,broken),new RegExp(name+" keyboard rectangle"));
 }
 assert.throws(()=>assertKeyboardShapeBoundsV1([0,0,96,96],bounds),/Free keyboard drag aspect/);
 assert.throws(()=>keyboardShapeBoundsV1({layers:[]}),/exactly one/);
});

test("exported pixels reject a rectangle rendered at the wrong aspect",async()=>{
 const colour="#1f77e0";
 const canvas=createCanvas(256,256),ctx=canvas.getContext("2d");
 ctx.fillStyle=colour;ctx.fillRect(10,10,96,48);
 const pixels=await renderedColourBoundsV1(canvas.toBuffer("image/png"),colour);
 assertKeyboardShapePixelsV1(bounds.free,pixels,"free");
 assert.throws(()=>assertKeyboardShapePixelsV1(bounds.square,pixels,"square"),/exported PNG aspect/);
});

test("the keyboard release proof rejects different entry bytes with the same length",async()=>{
 const origin="http://127.0.0.1:31000/",path="assets/draw.js",bytes=Buffer.from("let x=1");
 const manifest={entry:path,files:[{path,sha256:createHash("sha256").update(bytes).digest("hex"),bytes:bytes.length}]};
 const response={
  url:()=>new URL(path,origin).href,ok:()=>true,request:()=>({redirectedFrom:()=>null}),
  body:async()=>bytes,
 };
 await verifyDrawReleaseEntryV1(response,origin,manifest);
 await assert.rejects(verifyDrawReleaseEntryV1({...response,body:async()=>Buffer.from("let x=2")},origin,manifest),/entry digest changed/);
});
