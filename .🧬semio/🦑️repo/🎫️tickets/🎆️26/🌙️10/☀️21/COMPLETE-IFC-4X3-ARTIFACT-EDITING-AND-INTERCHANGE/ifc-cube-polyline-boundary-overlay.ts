/** 🔍 Adds source facts for 2D AdvancedBrep polyline boundaries. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

const digest=(source:string)=>createHash("sha256").update(source).digest("hex");
const replace=(source:string,anchor:string,result:string)=>{
  assert.equal(source.split(anchor).length,2,anchor);
  return source.replace(anchor,result);
};
const code="geometry.advanced-2d-polyline-boundary";
const en="A boundary polyline uses 2D points with 3D edge vertices. The preview needs a verified mapping between them.";
const de="Eine Begrenzungspolylinie verwendet 2D-Punkte mit 3D-Kantenpunkten. Für die Vorschau ist eine geprüfte Zuordnung erforderlich.";

function boundary(source:string){
  const kinds="'declared-self-intersection'|'two-dimensional-controls'";
  source=replace(source,kinds,kinds+"|'two-dimensional-polyline'");
  const curve="const curve=read(reference(edge.args[2]));";
  return replace(source,curve,curve+`
        if(curve.name==='IFCPOLYLINE'){
          shape(curve,1);
          const points=values(curve.args[0]);
          if(points.length<2)throw denied;
          let dimension=0;
          for(const point of points){
            signal?.throwIfAborted();yield;spend();
            const current=pointDimension(reference(point));
            if(dimension!==0&&dimension!==current)throw denied;
            dimension=current;
          }
          if(dimension===2)append('two-dimensional-polyline',edge.id,curve.id);
          continue;
        }
        `);
}

function geometry(source:string){
  const anchor="                if(dimensional.length)diagnostics.push(";
  const start=source.indexOf(anchor);
  assert.ok(start>=0&&source.indexOf(anchor,start+1)===-1);
  const end=source.indexOf("\n",start);
  assert.ok(end>start);
  return source.slice(0,end)+`
                const polylines=result.findings.filter(f=>f.kind==='two-dimensional-polyline');
                if(polylines.length)diagnostics.push({code:'${code}',severity:'warning',message:${JSON.stringify(en)},entityIds:[product.id,item.id,...polylines.flatMap(f=>[f.edgeId,f.curveId])]});`+source.slice(end);
}

function app(source:string){
  const existingEnglish='findingAdvanced2d: "A B-spline boundary uses 2D control points with 3D edge vertices; a validated mapping is required.",';
  const existingGerman='findingAdvanced2d: "Eine B-Spline-Begrenzung verwendet 2D-Kontrollpunkte mit 3D-Kantenpunkten; eine geprüfte Zuordnung ist erforderlich.",';
  source=replace(source,existingEnglish,existingEnglish+" findingAdvancedPolyline: "+JSON.stringify(en)+",");
  source=replace(source,existingGerman,existingGerman+" findingAdvancedPolyline: "+JSON.stringify(de)+",");
  const existingLocale='|| finding.code === "geometry.open-space-profile" ? locale : "en"';
  source=replace(source,existingLocale,'|| finding.code === "'+code+'" '+existingLocale);
  const existingMessage=': finding.code === "geometry.open-space-profile" ? text.findingOpenSpace : finding.message';
  return replace(source,existingMessage,': finding.code === "'+code+'" ? text.findingAdvancedPolyline '+existingMessage);
}

export function cubeBoundaryUpdates(){
  const updates=new Map<string,string>();
  const paths=[
    ["🚪️io/geometry/advanced-boundary.ts","3f43e0ea084530167d3ce5867f17c751d96a8ac068d16a95c6ca7a6547ef2712",boundary],
    ["🚪️io/geometry.ts","19f1f3e36b6397ae5d961b9c0518e6f08bb4dbda42410cd887663a8ee16a8965",geometry],
    ["🧪️prototype/app.ts","0654888511e9d73525cc4c95d4054118b0b02cb473df6659f4f4904cab19428b",app],
  ] as const;
  const plan=paths.map(([name,before,transform])=>{
    const file=join(root,name),source=readFileSync(file,"utf8");
    assert.equal(digest(source),before,name);
    const next=transform(source);
    updates.set(file,next);
    return {file:relative(process.cwd(),file).replaceAll("\\","/"),before,after:digest(next),bytes:Buffer.byteLength(next)};
  });
  return {updates,plan};
}
