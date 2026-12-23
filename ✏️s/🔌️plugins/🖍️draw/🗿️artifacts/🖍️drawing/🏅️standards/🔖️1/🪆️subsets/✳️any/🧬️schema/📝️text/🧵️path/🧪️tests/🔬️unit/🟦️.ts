/** 🧵️ Arc length lookup and glyph placement on a measured path, checked against an independent curve library. */
import {describe,expect,it} from "bun:test";
import {CurvePath,LineCurve,Vector2} from "three";
import law from "../🧫️fixtures/🔣️.json";
import type {PathSegment} from "@semio-tech/framework/2d";
import {measureTextPathVertex,placeTextPathGlyph,textPathPiece,textPathPoint,type DrawingTextPathSide,type DrawingTextPathVertex} from "../../🟦️.ts";

const measured=(vertices:readonly(readonly[number,number,boolean])[])=>vertices.reduce<DrawingTextPathVertex[]>((line,[x,y,jump])=>[...line,measureTextPathVertex(line,[x,y],jump)],[]);
const close=(actual:readonly number[],expected:readonly number[])=>actual.forEach((value,index)=>expect(Math.abs(value-expected[index]!)).toBeLessThan(law.tolerance));
const line=measured(law.line.map(([x,y])=>[x!,y!,false] as const));

describe("text path",()=>{
  it("finds the points an independent curve library states",()=>{
    const curve=new CurvePath<Vector2>();
    for(let index=1;index<law.line.length;index++)curve.add(new LineCurve(new Vector2(...law.line[index-1]!),new Vector2(...law.line[index]!)));
    for(const row of law.points){
      const found=textPathPoint(line,row.at)!,independent=curve.getPoint(row.at/curve.getLength());
      close(found.point,row.point);close(found.tangent,row.tangent);close(found.point,[independent.x,independent.y]);
    }
    for(const at of law.outside)expect(textPathPoint(line,at)).toBeNull();
  });
  it("stands glyphs on either side",()=>{
    for(const row of law.placements){
      const place=placeTextPathGlyph(line,{layerId:"path",startOffset:row.startOffset,side:row.side as DrawingTextPathSide},[law.glyph.textOrigin[0]!,law.glyph.textOrigin[1]!],law.glyph.x,law.glyph.advance);
      if(row.probe===null)expect(place,row.name).toBeNull();else close(place!([law.glyph.probe[0]!,law.glyph.probe[1]!]),row.probe);
    }
  });
  it("adds no length across a jump",()=>{
    const jumped=measured(law.jump.vertices as [number,number,boolean][]);
    expect(jumped.map(vertex=>vertex[2])).toEqual(law.jump.lengths);
    close(textPathPoint(jumped,law.jump.at)!.point,law.jump.point);
  });
  it("samples curves and stands glyphs where an independent curve library states",()=>{
    const{paths,cases,glyphs,baseline,pointTolerance,tangentTolerance}=law.curves;
    for(const row of cases){
      const line:DrawingTextPathVertex[]=[];let pen:[number,number]=[0,0],start:[number,number]=[0,0];
      for(const segment of paths[row.path as keyof typeof paths] as PathSegment[])for(let at=0;;){
        const{pieces,point,tangent,jump}=textPathPiece(segment,pen,start,at);line.push(measureTextPathVertex(line,point,jump,tangent));
        if(++at<pieces)continue;
        pen=segment.kind==="close"?start:point;if(jump)start=point;break;
      }
      row.placements.forEach((expected,index)=>{
        const[x,advance]=glyphs[index]!,middle=x!+advance!/2;
        const place=placeTextPathGlyph(line,{layerId:"path",startOffset:row.startOffset,side:row.side as DrawingTextPathSide},[baseline[0]!,baseline[1]!],x!,advance!);
        if(expected===null){expect(place,row.name).toBeNull();return;}
        const centre=place!([middle,baseline[1]!]),along=place!([middle+1,baseline[1]!]);
        for(const axis of [0,1] as const){
          expect(Math.abs(centre[axis]-expected[axis]!),row.name).toBeLessThan(pointTolerance);
          expect(Math.abs(along[axis]-centre[axis]-expected[axis+2]!),row.name).toBeLessThan(tangentTolerance);
        }
      });
    }
  });
});
