import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
export const sourceFile=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts');
export const preimage='f709d810765ebd9601049e9f011e3803e81a558a6c0cd1062ef4063df4573b18';
function replace(input:string,a:string,b:string){if(input.split(a).length!==2)throw Error('Vertex provenance anchor: '+a.slice(0,100));return input.replace(a,b);}
export function vertexProvenanceSource(input:string){
 input=replace(input,'type SectionPlane } from "./section.ts";','type SectionPlane, type SectionTriangle, type SectionTriangleInput } from "./section.ts";');
 input=replace(input,'type Frame = {',`/** 📍 Return an exact source mesh vertex only for an original projected corner. */
const sourceMeshes=new WeakMap<PreviewFace,IfcTriangleMesh>(),sourceCornerMasks=new WeakMap<PreviewFace,number>();
export function previewOriginalMesh(face:PreviewFace):IfcTriangleMesh|undefined{return sourceMeshes.get(face);}
export function previewOriginalVertex(face:PreviewFace,corner:number):Readonly<Point>|undefined{
 const mesh=sourceMeshes.get(face);if(!mesh||!Number.isInteger(corner)||corner<0||corner>2)return;
 const source=((sourceCornerMasks.get(face)??57)>>(2*corner))&3;if(!source)return;
 const index=mesh.indices[face.cornerOffset+source-1];return index===undefined?undefined:mesh.positions[index];
}
function rememberOriginal(face:PreviewFace,mesh:IfcTriangleMesh,corners:number):void{sourceMeshes.set(face,mesh);if(corners!==57)sourceCornerMasks.set(face,corners);}
function originalCorners(clipped:SectionTriangle,source:SectionTriangleInput):number{
 let result=0;for(let corner=0;corner<3;corner++){const vertex=clipped[corner]!;for(let index=0;index<3;index++){if(vertex.barycentric[index]!==1||vertex.barycentric.some((v,i)=>i!==index&&v!==0)||!vertex.position.every((v,i)=>v===source[index]![i]))continue;result|=(index+1)<<(2*corner);break;}}return result;
}

type Frame = {`);
 input=replace(input,'  surfaceEdges?: boolean;','  surfaceEdges?: boolean;\n  retainSourceVertices?: boolean;');
 input=replace(input,'  const { pixelRatio, identify, pickIndex, section, width, height, wireframe, view: { meshes, textures, meshBounds } } = frame;','  const { pixelRatio, identify, pickIndex, section, width, height, wireframe, retainSourceVertices, view: { meshes, textures, meshBounds } } = frame;');
 input=replace(input,'      if (!section) faces.push({ points: [a, b, c], paint: facePaint, target, depth: a[2] + b[2] + c[2], texture, cornerOffset: index });',`      if (!section) {const face:PreviewFace={ points: [a, b, c], paint: facePaint, target, depth: a[2] + b[2] + c[2], texture, cornerOffset: index };if(retainSourceVertices)rememberOriginal(face,mesh,57);faces.push(face);}`);
 input=replace(input,'        if (prepared === "retained") faces.push({ points: [a, b, c], paint: facePaint, target, depth: a[2] + b[2] + c[2], texture, cornerOffset: index, uv: undefined });',`        if (prepared === "retained") {const face:PreviewFace={ points: [a, b, c], paint: facePaint, target, depth: a[2] + b[2] + c[2], texture, cornerOffset: index, uv: undefined };if(retainSourceVertices)rememberOriginal(face,mesh,57);faces.push(face);}`);
 input=replace(input,'          faces.push({ points, paint: facePaint, target, depth: points[0][2] + points[1][2] + points[2][2], texture, cornerOffset: index, uv });',`          const face:PreviewFace={ points, paint: facePaint, target, depth: points[0][2] + points[1][2] + points[2][2], texture, cornerOffset: index, uv };if(retainSourceVertices)rememberOriginal(face,mesh,originalCorners(clipped,source));faces.push(face);`);
 return input;
}
export function register(){const source=readFileSync(sourceFile,'utf8');if(createHash('sha256').update(source).digest('hex')!==preimage)throw Error('Vertex provenance preimage changed');const contents=vertexProvenanceSource(source);plugin({name:'vertex-provenance',setup(build){const filter=new RegExp('^'+sourceFile.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(sourceFile)}));}});}
