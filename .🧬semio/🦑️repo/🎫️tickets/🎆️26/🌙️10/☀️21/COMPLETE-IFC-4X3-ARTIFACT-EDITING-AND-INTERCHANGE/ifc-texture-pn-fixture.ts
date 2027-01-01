/** 🧱 Builds the neutral asymmetric PnIndex texture specimen. */
import assert from "node:assert/strict";
import {makeIfcTexturePreviewFixture} from "./ifc-texture-preview-fixture.ts";
import vector from "./ifc-texture-pn.json";

export const pnReal=(n:number)=>Number.isInteger(n)?n+".":String(n);
export const pnRows=(v:number[][],convert:(n:number)=>string=String)=>"("+v.map(row=>"("+row.map(convert).join(",")+")").join(",")+")";
export const pnList=(v:number[])=>"("+v.join(",")+")";
const replace=(s:string,id:number,body:string)=>{const p=new RegExp("^#"+id+"\\s*=.*;$","mu");assert.equal([...s.matchAll(new RegExp(p.source,"gmu"))].length,1);return s.replace(p,()=>"#"+id+"="+body+";");};

/** 🎨 Produces authored corner domains with optional placed proxy and origin placement. */
export async function makePnTextureFixture(placed=true):Promise<string>{
 let s=(await makeIfcTexturePreviewFixture({placed})).toString("utf8");
 s=replace(s,49,"IFCCARTESIANPOINTLIST3D("+pnRows(vector.points,pnReal)+",$)");
 s=replace(s,48,"IFCTRIANGULATEDFACESET(#49,"+pnRows(vector.normals,pnReal)+",.F.,"+pnRows(vector.triangles)+","+pnList(vector.pn)+")");
 s=replace(s,53,"IFCTEXTUREVERTEXLIST("+pnRows(vector.uv,pnReal)+")");
 s=replace(s,51,"IFCINDEXEDTRIANGLETEXTUREMAP((#57),#48,#53,"+pnRows(vector.uvTriangles)+")");
 if(placed)s=replace(s,1003,"IFCLOCALPLACEMENT($,#1004)")+"";
 if(placed)s=s.replace("#1003=IFCLOCALPLACEMENT($,#1004);","#1003=IFCLOCALPLACEMENT($,#1004);\n#1004=IFCAXIS2PLACEMENT3D(#1005,$,$);\n#1005=IFCCARTESIANPOINT((0.,0.,0.));");
 return s;
}

/** 🎯 Interior world samples and independently calculated four-color image pixels. */
export const pnPixelSamples:[[number,number],number[]][]=[
 [[1.2,.45],[255,255,0,255]],[[3.4,.45],[255,0,0,255]],[[3.4,2.1],[0,0,255,255]],
 [[.6,.75],[0,255,0,255]],[[2.8,2.4],[0,0,255,255]],[[.6,1.85],[255,0,0,255]],
];
