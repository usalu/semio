import assert from "node:assert/strict";

/** 🧭️ Plans a reversible pan around fixed-centre zoom without leaving the actual canvas. */
export function visiblePanePlanV1(box, markerHeight, fixture){
 const {x,y,width,height}=box;
 assert([x,y,width,height,markerHeight].every(Number.isFinite)&&width>0&&height>0&&markerHeight>0);
 assert(Number.isSafeInteger(fixture.zoomSteps)&&fixture.zoomSteps>0&&fixture.zoomFactor>1);
 const zoom=fixture.zoomFactor**fixture.zoomSteps,edge=fixture.edgeCss,margin=fixture.marginCss;
 const available=height/2-edge,away=(height/2+markerHeight/2+margin)/zoom;
 assert(available>0&&away<available,"Canvas is too small for a safe offscreen calibration");
 const distance=away*zoom,steps=Math.ceil(distance/available),step=distance/steps;
 const center=[x+width/2,y+height/2];
 const pan=delta=>({from:center,to:[center[0],center[1]+delta]});
 return {zoom,away,distance,hide:pan(-away),reveal:Array.from({length:steps},()=>pan(step))};
}
