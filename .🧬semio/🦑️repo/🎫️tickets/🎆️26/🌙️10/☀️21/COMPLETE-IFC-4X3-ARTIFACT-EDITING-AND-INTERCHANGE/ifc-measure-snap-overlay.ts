import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
import {vertexProvenanceSource,sourceFile as renderFile,preimage as renderPreimage} from './ifc-vertex-provenance-overlay.ts';
export {renderFile};
export const appFile=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts'),htmlFile=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/index.html');
export const pins=new Map([[renderFile,renderPreimage],[appFile,'9a8d8b3a9787a4b5462e3f56a7042befe11ebd8d0614cf83f92234d906d16081'],[htmlFile,'d7fd20a161f9560b174792a26860ce55e2e08fbff1e6beca1989593ad3954fff']]);
function replace(input:string,a:string,b:string){if(input.split(a).length!==2)throw Error('Measure snap anchor: '+a.slice(0,100));return input.replace(a,b);}
export function snapRenderSource(input:string){input=vertexProvenanceSource(input);return replace(input,'type Frame = {',`type SnapFrame={faces:readonly PreviewFace[];pickIndex?:PreviewPickIndex;width:number;height:number;pixelRatio:number;wireframe?:boolean;surfaceEdges:boolean};
/** 🧲 Find a provably painted source vertex on the already-hit face within a bounded click-time search. */
export function* snapVisibleVertexSteps(frame:SnapFrame,faceIndex:number,x:number,y:number,limit=2048):Generator<void,Point|undefined>{
 if(frame.wireframe||frame.surfaceEdges||!Number.isFinite(x)||!Number.isFinite(y)||!Number.isFinite(frame.pixelRatio)||!(frame.pixelRatio>0)||!Number.isSafeInteger(limit)||limit<1)return;
 const face=frame.faces[faceIndex];if(!face||face.texture||face.paint.opacity!==1)return;
 const radius=10*frame.pixelRatio,near:{point:Readonly<Point>;screen:Point;distance:number}[]=[];
 for(let corner=0;corner<3;corner++){const point=previewOriginalVertex(face,corner),screen=face.points[corner]!;if(!point||!point.every(Number.isFinite)||!screen.every(Number.isFinite)||screen[0]<0||screen[0]>=frame.width||screen[1]<0||screen[1]>=frame.height)continue;const distance=Math.hypot(screen[0]-x,screen[1]-y);if(distance<=radius)near.push({point,screen,distance});}
 near.sort((a,b)=>a.distance-b.distance);let visited=0;
 const edge=(a:Point,b:Point,x:number,y:number)=>(b[0]-a[0])*(y-a[1])-(b[1]-a[1])*(x-a[0]);
 const segmentDistance=(a:Point,b:Point,x:number,y:number)=>{const dx=b[0]-a[0],dy=b[1]-a[1],size=dx*dx+dy*dy;if(!Number.isFinite(size)||size===0)return Infinity;const t=Math.max(0,Math.min(1,((x-a[0])*dx+(y-a[1])*dy)/size));return Math.hypot(x-a[0]-t*dx,y-a[1]-t*dy);};
 for(const candidate of near){const [sx,sy]=candidate.screen;
  for(let index=frame.faces.length-1;index>=0;index--){if(++visited>Math.min(limit,2048))return;yield;const other=frame.faces[index];if(!other||other.paint.opacity===0)continue;const [a,b,c]=other.points,area=edge(a,b,c[0],c[1]);if(!Number.isFinite(area)||Math.abs(area)<1e-6)continue;const sign=Math.sign(area),inside=sign*edge(a,b,sx,sy)>=0&&sign*edge(b,c,sx,sy)>=0&&sign*edge(c,a,sx,sy)>=0;if(!inside){if(Math.min(segmentDistance(a,b,sx,sy),segmentDistance(b,c,sx,sy),segmentDistance(c,a,sx,sy))<=1)break;continue;}if(other.texture||other.paint.opacity!==1)break;for(let i=0;i<3;i++){const point=previewOriginalVertex(other,i);if(point&&point.every((v,k)=>v===candidate.point[k]))return [...candidate.point] as Point;}break;
  }
 }
}
type Frame = {`);}
export function snapAppSource(input:string){
 input=replace(input,'import { drawMeasurement, drawPreview, focusPreviewBounds, paintPreviewFaces, previewProjection,','import { drawMeasurement, drawPreview, focusPreviewBounds, paintPreviewFaces, previewProjection, snapVisibleVertexSteps,');
 input=replace(input,'measure: "Measure distance", measureCenter: "Use viewport center", measureClear: "Clear measurement",','measure: "Measure distance", measureCenter: "Use viewport center", measureClear: "Clear measurement", measureSnap: "Snap to visible vertices (solid, surface edges off)", measureSnapFallback: "No verified vertex; free measurement",');
 input=replace(input,'measure: "Abstand messen", measureCenter: "Ansichtsmitte verwenden", measureClear: "Messung löschen",','measure: "Abstand messen", measureCenter: "Ansichtsmitte verwenden", measureClear: "Messung löschen", measureSnap: "An sichtbare Eckpunkte fangen (gefüllt, Flächenkanten aus)", measureSnapFallback: "Kein sicherer Eckpunkt; freie Messung",');
 input=replace(input,'const measureCenter = element<HTMLButtonElement>("measure-center");','const measureCenter = element<HTMLButtonElement>("measure-center");\nconst measureSnap = element<HTMLButtonElement>("measure-snap");');
 input=replace(input,'let measuring = false;','let measuring = false;\nlet snapEnabled = false;');
 input=replace(input,'section:SectionPlane|undefined;wireframe:boolean};','section:SectionPlane|undefined;wireframe:boolean;retainSourceVertices:boolean};');
 input=replace(input,'  measureCenter.disabled = !measuring || !!operation;','  measureCenter.disabled = !measuring || !!operation;\n  measureSnap.disabled = !measuring || !!operation || wireframe || surfaceEdges;\n  measureSnap.setAttribute("aria-pressed",String(snapEnabled));');
 input=replace(input,'  measureCenter.textContent = text.measureCenter;','  measureCenter.textContent = text.measureCenter;\n  measureSnap.textContent = text.measureSnap;');
 input=replace(input,'pixelRatio,section:activeSection(owner),wireframe};','pixelRatio,section:activeSection(owner),wireframe,retainSourceVertices:measuring&&snapEnabled&&!surfaceEdges&&!wireframe};');
 input=replace(input,'a.wireframe===b.wireframe&&a.section?.axis','a.wireframe===b.wireframe&&a.retainSourceVertices===b.retainSourceVertices&&a.section?.axis');
 input=replace(input,'section, wireframe:input.wireframe, surfaceEdges,','section, wireframe:input.wireframe, surfaceEdges, retainSourceVertices:input.retainSourceVertices,');
 input=replace(input,'      const { points: [a, b, c], paint, target } = shown.faces[next.value]!;','      const faceIndex=next.value;\n      const { points: [a, b, c], paint, target } = shown.faces[faceIndex]!;');
 input=replace(input,`        measured = measured.length === 1 ? [measured[0]!, point] : [point];
        updateMeasurement();
        scheduleDraw();`,`        const finish=(chosen:Point,fallback=false)=>{if(!valid())return;measured=measured.length===1?[measured[0]!,chosen]:[chosen];updateMeasurement();if(fallback&&locale)measureStatus.textContent=labels[locale].measureSnapFallback+" · "+measureStatus.textContent;scheduleDraw();};
        if(inputSnapAvailable()){
          const steps=snapVisibleVertexSteps({...shown,surfaceEdges},faceIndex,x,y);let checked=0;
          const advance=()=>{if(!valid()){steps.return(undefined);return;}const until=performance.now()+6;let result=steps.next();while(!result.done){if(++checked%256===0&&performance.now()>=until){hostContinuations.schedule(advance,0,"ifc-vertex-snap");return;}result=steps.next();}finish(result.value??point,result.value===undefined);};advance();
        }else finish(point);`);
 input=replace(input,'function pickFace(clientX: number, clientY: number): void {','function inputSnapAvailable():boolean{return measuring&&snapEnabled&&!surfaceEdges&&!wireframe;}\n\nfunction pickFace(clientX: number, clientY: number): void {');
 input=replace(input,'measureClear.onclick = () => { resetMeasurement(); scheduleDraw(); };','measureSnap.onclick = () => {if(measureSnap.disabled)return;snapEnabled=!snapEnabled;pickGeneration++;updateMeasurement();scheduleDraw();};\nmeasureClear.onclick = () => { resetMeasurement(); scheduleDraw(); };');
 return input;
}
export function snapHtmlSource(input:string){return replace(input,'                <button type="button" id="measure-center"></button>','                <button type="button" id="measure-snap" aria-pressed="false" disabled></button>\n                <button type="button" id="measure-center"></button>');}
export function register(){const read=(path:string)=>{const source=readFileSync(path,'utf8');if(createHash('sha256').update(source).digest('hex')!==pins.get(path))throw Error('Measure snap preimage changed: '+path);return source;};const sources=new Map([[renderFile,snapRenderSource(read(renderFile))],[appFile,snapAppSource(read(appFile))]]);read(htmlFile);plugin({name:'measure-snap',setup(build){for(const [path,contents] of sources){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}});}
