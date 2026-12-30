/** 🪟 Proposes a conservative viewport screen for the existing native canvas painter. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {plugin} from "bun";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

export const file=join(root,"🧪️prototype/render.ts");
export const preimage="40084f3a4aa36cec650ac70aa89e50d82db4170701048ddca5e2014dfdf86b33";

export function viewportCullingUpdates(){
  let source=readFileSync(file,"utf8");
  assert.equal(createHash("sha256").update(source).digest("hex"),preimage);
  const replace=(anchor:string,replacement:string)=>{
    assert.equal(source.split(anchor).length,2,"viewport culling source anchor");
    source=source.replace(anchor,replacement);
  };
  replace(`  const { left, top, right, bottom } = projectedBounds(bounds, project);
  return !(right < -margin || bottom < -margin || left > width + margin || top > height + margin);
}`,`  return !boundsOutsideViewport(projectedBounds(bounds, project), width, height, margin);
}

function boundsOutsideViewport({ left, top, right, bottom }: ReturnType<typeof projectedBounds>, width: number, height: number, margin: number): boolean {
  return right < -margin || bottom < -margin || left > width + margin || top > height + margin;
}`);
  replace(`  for (const mesh of meshes) {
    const bounds = meshBounds?.get(mesh);
    if (bounds && !projectedBoundsVisible(bounds, project, width, height, margin)) {`,`  const paintMargin = 2 * margin + 2;
  const paintRight = width + paintMargin, paintBottom = height + paintMargin;
  for (const mesh of meshes) {
    const bounds = meshBounds?.get(mesh);
    const screen = bounds && projectedBounds(bounds, project);
    if (screen && boundsOutsideViewport(screen, width, height, margin)) {`);
  replace(`    const vertices: Point[] = [];
    for (const point of mesh.positions) {
      vertices.push(project(point));`,`    const vertices: Point[] = [];
    const crossesMargin = !screen || screen.left < -paintMargin || screen.top < -paintMargin || screen.right > paintRight || screen.bottom > paintBottom;
    const edgeMasks = crossesMargin && !section && !retainSourceVertices ? new Uint8Array(mesh.positions.length) : undefined;
    for (const point of mesh.positions) {
      const projectedPoint = project(point);
      if (edgeMasks) {
        const [x, y] = projectedPoint;
        const horizontal = x < -paintMargin ? 1 : x > paintRight ? 2 : 0;
        const vertical = y < -paintMargin ? 4 : y > paintBottom ? 8 : 0;
        edgeMasks[vertices.length] = horizontal | vertical;
      }
      vertices.push(projectedPoint);`);
  replace("      const a = vertices[mesh.indices[index]!]!, b = vertices[mesh.indices[index + 1]!]!, c = vertices[mesh.indices[index + 2]!]!;",`      const ia = mesh.indices[index]!, ib = mesh.indices[index + 1]!, ic = mesh.indices[index + 2]!;
      if (edgeMasks && (edgeMasks[ia]! & edgeMasks[ib]! & edgeMasks[ic]!) !== 0) {
        if (++projected % batch === 0) yield projected / units / 3;
        continue;
      }
      const a = vertices[ia]!, b = vertices[ib]!, c = vertices[ic]!;`);
  return new Map([[file,source]]);
}

if(process.env.IFC_VIEWPORT_CULLING_PROBE==="1"){
  const source=viewportCullingUpdates().get(file)!;
  plugin({name:"viewport-culling-proposal",setup(builder){
    builder.onLoad({filter:/\/render[.]ts$/u},args=>{
      if(args.path===file)return{contents:source,loader:"ts"};
    });
  }});
}
