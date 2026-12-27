/** 🧵️ Offset handle position and drag on the shared closed path, checked against an independent curve library. */
import {expect,test} from "bun:test";
import {CurvePath,LineCurve,Vector2} from "three";
import law from "./🧫️fixtures/🔣️.json";
import {measureTextPathVertex,type DrawingTextPathSide,type DrawingTextPathVertex} from "../../../../📝️text/🧵️path/🟦️.ts";
import {textPathDrag,textPathOffsetPoint} from "../🟦️.ts";

test("the start offset handle follows the shared drags",()=>{
  const corners=law.polygon as [number,number][],curve=new CurvePath<Vector2>(),line:DrawingTextPathVertex[]=[];
  corners.forEach((corner,index)=>{line.push(measureTextPathVertex(line,corner,index===0));if(index>0)curve.add(new LineCurve(new Vector2(...corners[index-1]!),new Vector2(...corner)));});
  for(const row of law.drags){
    const path={layerId:"path",startOffset:row.startOffset,side:row.side as DrawingTextPathSide},handle=textPathOffsetPoint(line,path)!,length=curve.getLength();
    const held=Math.min(length,Math.max(0,row.startOffset)),independent=curve.getPoint((row.side==="left"?held:length-held)/length);
    expect(handle[0],row.name).toBeCloseTo(row.handle[0]!,9);expect(handle[1],row.name).toBeCloseTo(row.handle[1]!,9);
    expect(handle[0],row.name).toBeCloseTo(independent.x,9);expect(handle[1],row.name).toBeCloseTo(independent.y,9);
    expect(textPathDrag(line,path,handle,row.cursor as [number,number])!.startOffset,row.name).toBeCloseTo(row.expected,9);
  }
  for(const row of law.bounds)expect(textPathDrag(line,{layerId:"path",startOffset:row.startOffset,side:row.side as DrawingTextPathSide},row.from as [number,number],row.cursor as [number,number])!.startOffset,row.name).toBe(row.expected);
});
