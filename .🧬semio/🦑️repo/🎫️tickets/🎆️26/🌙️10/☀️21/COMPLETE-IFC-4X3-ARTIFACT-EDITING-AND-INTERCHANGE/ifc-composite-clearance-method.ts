/** 📏 Source-segment topology gate for an axis-aligned D outline and one circular hole. */
export const clearanceMethod=String.raw`  certifyCompositeClearance(polygons:Point[][]):void {
    if(!polygons.some(p=>this.compositeSegments.has(p)))return;
    if(polygons.length!==2)return fail('unsupported-composite-topology');
    const outer=this.compositeSegments.get(polygons[0]),inner=this.compositeSegments.get(polygons[1]);
    if(!outer||!inner||outer.length!==4||inner.length!==2)return fail('unsupported-composite-topology');
    const arcs=outer.filter(s=>s.kind==='arc'),lines=outer.filter(s=>s.kind==='line');
    if(arcs.length!==1||lines.length!==3||arcs[0].kind!=='arc'||arcs[0].quarters!==2)return fail('unsupported-composite-topology');
    const arc=arcs[0],holeA=inner[0],holeB=inner[1];
    if(holeA.kind!=='arc'||holeB.kind!=='arc'||holeA.quarters!==2||holeB.quarters!==2||holeA.direction!==holeB.direction||holeA.radius!==holeB.radius)return fail('unsupported-composite-hole');
    const same=(a:Point,b:Point)=>a.every((n,i)=>n===b[i]);
    if(!same(holeA.center,holeB.center)||!same(holeA.start,holeB.end)||!same(holeA.end,holeB.start))return fail('unsupported-composite-hole');
    const points=outer.map(s=>s.start),xs=points.map(p=>p[0]),ys=points.map(p=>p[1]),minX=Math.min(...xs),maxX=Math.max(...xs),minY=Math.min(...ys),maxY=Math.max(...ys),extent=Math.max(maxX-minX,maxY-minY);
    if(!(extent>0)||!Number.isFinite(extent)||Math.max(Math.abs(minX),Math.abs(maxX),Math.abs(minY),Math.abs(maxY))/extent>1e6)return fail('ill-conditioned-composite-boundary');
    const margin=extent*1e-7,corners=new Set(points.map(p=>p[0]+','+p[1]));
    if(corners.size!==4||points.some(p=>(p[0]!==minX&&p[0]!==maxX)||(p[1]!==minY&&p[1]!==maxY))||lines.some(s=>(s.start[0]===s.end[0])===(s.start[1]===s.end[1])))return fail('unsupported-composite-topology');
    const vertical=arc.start[0]===arc.end[0]&&arc.start[1]!==arc.end[1],horizontal=arc.start[1]===arc.end[1]&&arc.start[0]!==arc.end[0];
    if(!vertical&&!horizontal)return fail('unsupported-composite-topology');
    const dx=arc.start[0]-arc.center[0],dy=arc.start[1]-arc.center[1],midX=arc.center[0]-arc.direction*dy,midY=arc.center[1]+arc.direction*dx;
    if(!(midX<minX-margin||midX>maxX+margin||midY<minY-margin||midY>maxY+margin))return fail('unsupported-composite-topology');
    const x=holeA.center[0],y=holeA.center[1],r=holeA.radius;
    if(!(x-r>minX+margin&&x+r<maxX-margin&&y-r>minY+margin&&y+r<maxY-margin))return fail('composite-boundary-clearance');
    this.tick();
  }
`;
