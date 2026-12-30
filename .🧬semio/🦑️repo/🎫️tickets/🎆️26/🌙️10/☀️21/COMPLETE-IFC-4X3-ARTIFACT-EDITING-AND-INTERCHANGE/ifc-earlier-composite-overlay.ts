/** 🧷 Ticket-only source transform for bounded Cartesian composite profiles. */
import {createHash} from 'node:crypto';
import {clearanceMethod} from './ifc-composite-clearance-method.ts';
const method=String.raw`  compositeProfileCurve(curve: GeometryEntity<V>): Point[] {
    if(curve.args.length!==2||values.enumeration(curve.args[1])!=='F')fail('unsupported-composite-profile');
    let sampled=false,firstId:bigint|undefined,lastId:bigint|undefined;const segments:CompositeSegment[]=[];const result:Point[]=[],same=(a:Point,b:Point)=>a.every((n,i)=>n===b[i]);
    for(const segmentId of this.references(curve,0)){
      this.tick();const segment=this.entity(segmentId);
      if(segment.name!=='IFCCOMPOSITECURVESEGMENT'||segment.args.length!==3||values.enumeration(segment.args[0])!=='CONTINUOUS')fail('unsupported-composite-segment');
      const sameSense=values.enumeration(segment.args[1]);if(sameSense!=='T'&&sameSense!=='F')fail('unsupported-composite-segment-sense');
      const parent=this.entity(ref(segment,2)??fail('missing-composite-parent'));let points:Point[]=[],startId:bigint|undefined,endId:bigint|undefined,arc:{center:Point;centerId:bigint;circleId:bigint;radius:number;quarters:number;direction:number}|undefined;
      if(parent.name==='IFCPOLYLINE'){
        if(parent.args.length!==1)fail('invalid-composite-polyline');
        for(const id of this.references(parent,0)){this.requireDimension(id,2);points.push(this.point(id));if(startId===undefined)startId=id;endId=id;}
        if(points.length!==2)fail('invalid-composite-polyline');
      } else if(parent.name==='IFCTRIMMEDCURVE'){
        if(parent.args.length!==5||values.enumeration(parent.args[4])!=='CARTESIAN')fail('unsupported-composite-trim');
        const sense=values.enumeration(parent.args[3]);if(sense!=='T'&&sense!=='F')fail('unsupported-composite-trim-sense');
        const circle=this.entity(ref(parent,0)??fail('missing-composite-circle'));if(circle.name!=='IFCCIRCLE'||circle.args.length!==2)fail('unsupported-composite-basis');
        const placement=this.entity(ref(circle,0)??fail('missing-composite-circle-placement'));if(placement.name!=='IFCAXIS2PLACEMENT2D'||placement.args.length!==2||optionalRef(placement,1)!==undefined)fail('unsupported-composite-circle-placement');
        const centerId=ref(placement,0)??fail('missing-composite-center');this.requireDimension(centerId,2);const center=this.point(centerId),radius=real(circle.args[1]);
        if(!(radius>=2.2250738585072014e-308)||Math.max(Math.abs(center[0]),Math.abs(center[1]))/radius>1e6||center.slice(0,2).some(c=>!Number.isFinite(c+radius)||!Number.isFinite(c-radius)||c+radius===c||c-radius===c))fail('ill-conditioned-composite-circle');
        const a=aggregate(parent.args[1]),b=aggregate(parent.args[2]);if(a.length!==1||b.length!==1)fail('unsupported-composite-trim-select');
        const aid=values.reference(a[0])??fail('unsupported-composite-trim-select'),bid=values.reference(b[0])??fail('unsupported-composite-trim-select');startId=aid;endId=bid;this.requireDimension(aid,2);this.requireDimension(bid,2);
        const start=this.point(aid),end=this.point(bid),cardinal=(p:Point)=>{const x=p[0]-center[0],y=p[1]-center[1];if(center[0]+x!==p[0]||center[1]+y!==p[1])return -1;if(x===radius&&y===0)return 0;if(x===0&&y===radius)return 1;if(x===-radius&&y===0)return 2;if(x===0&&y===-radius)return 3;return -1;},i=cardinal(start),j=cardinal(end);
        if(i<0||j<0||i===j)fail('unsupported-composite-trim-points');sampled=true;const quarters=sense==='T'?(j-i+4)%4:(i-j+4)%4,count=quarters*CURVE_SEGMENTS/4,direction=sense==='T'?1:-1;arc={center,centerId,circleId:circle.id,radius,quarters,direction};points.push(start);
        for(let k=1;k<=count;k++){this.tick();const angle=(i*Math.PI/2)+direction*k*2*Math.PI/CURVE_SEGMENTS,p:Point=k===count?end:[center[0]+radius*Math.cos(angle),center[1]+radius*Math.sin(angle),0];if(p.some(n=>!Number.isFinite(n)))fail('nonfinite-composite-point');if(same(points[points.length-1],p))fail('collapsed-composite-sample');points.push(p);}
      } else return fail('unsupported-composite-parent-'+parent.name);
      if(startId===undefined||endId===undefined)return fail('missing-composite-endpoint');if(sameSense==='F'){points.reverse();[startId,endId]=[endId,startId];if(arc)arc.direction=-arc.direction;}if(firstId===undefined)firstId=startId;else if(lastId!==startId)fail('disconnected-composite-profile');lastId=endId;segments.push(arc?{kind:'arc',start:points[0],end:points[points.length-1],startId,endId,...arc}:{kind:'line',start:points[0],end:points[points.length-1],startId,endId});if(!result.length)result.push(points[0]);else if(!same(result[result.length-1],points[0]))fail('disconnected-composite-profile');
      for(let i=1;i<points.length;i++){this.tick();result.push(points[i]);}
    }
    if(result.length<4||firstId!==lastId||!same(result[0],result[result.length-1]))fail('composite-profile-must-close');result.pop();this.sampledComposite ||= sampled;this.compositeSegments.set(result,segments);return result;
  }
`;
function replace(source:string,before:string,after:string){if(source.split(before).length!==2)throw Error('Composite geometry anchor changed');return source.replace(before,after)}
export function compositeGeometry(source:string){
 if(createHash('sha256').update(source).digest('hex')!=='0a08d489dd00141e18b8ca6e4db9f9a27bf3886d845747a9afe8b96505d488b1')throw Error('Composite geometry preimage changed');
 source=replace(source,'export type Triangle = [number, number, number];','export type Triangle = [number, number, number];\ntype CompositeSegment = {kind:\'line\';start:Point;end:Point;startId:bigint;endId:bigint}|{kind:\'arc\';start:Point;end:Point;startId:bigint;endId:bigint;center:Point;centerId:bigint;circleId:bigint;radius:number;quarters:number;direction:number};');
 source=replace(source,'  vertices = 0;','  sampledComposite = false;\n  compositeSegments = new WeakMap<Point[],CompositeSegment[]>();\n  vertices = 0;');
 source=replace(source,'  product(product:GeometryEntity<V>,shape:GeometryEntity<V>):void{\n    let meshes=this.productMeshes(product,shape);','  product(product:GeometryEntity<V>,shape:GeometryEntity<V>):void{\n    this.sampledComposite=false;\n    let meshes=this.productMeshes(product,shape);');
 source=replace(source,'    for(const mesh of meshes)this.scene.meshes.push(mesh);','    for(const mesh of meshes)this.scene.meshes.push(mesh);\n    if(meshes.length&&this.sampledComposite)this.scene.issues.push({entity:product.id,reason:"sampled-composite-profile-preview"});');
 source=replace(source,'    const polygons = this.profileRings(profile), direction = normalize(this.point(directionId, true));','    const polygons = this.profileRings(profile), direction = normalize(this.point(directionId, true));\n    try{this.certifyCompositeClearance(polygons);}catch(error){if(this.scene.status!=="complete")throw error;return fail("unsupported-profile-curve-IFCCOMPOSITECURVE");}');
 source=replace(source,'  profileCurve(id: bigint): Point[] {',method+clearanceMethod+'  profileCurve(id: bigint): Point[] {');
 source=replace(source,'    if (curve.name === "IFCINDEXEDPOLYCURVE") return this.indexedProfileCurve(curve);','    if (curve.name === "IFCCOMPOSITECURVE") {try{return this.compositeProfileCurve(curve);}catch(error){if(this.scene.status!=="complete")throw error;return fail("unsupported-profile-curve-IFCCOMPOSITECURVE");}}\n    if (curve.name === "IFCINDEXEDPOLYCURVE") return this.indexedProfileCurve(curve);');
 return source;
}
