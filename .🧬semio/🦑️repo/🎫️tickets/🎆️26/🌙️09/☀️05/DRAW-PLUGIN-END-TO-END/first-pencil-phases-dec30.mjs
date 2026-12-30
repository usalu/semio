import assert from "node:assert/strict";

/** ⏱️ Keeps browser navigation visibility and driver gesture timing in their respective clock domains. */
export function firstPencilMetricsV1(phases,clock){
 const names=["navigate","boot-manifest","editor-visible","pencil-ready","gesture-start","gesture-release","pencil-layer-published","frame-after-publication"];
 assert.deepEqual(phases.filter(row=>row.elapsedMs!==undefined).map(row=>row.name),names,"Invalid phase order");
 const times=names.map(name=>phases.find(row=>row.name===name).elapsedMs);
 assert(times.every((value,index)=>Number.isFinite(value)&&value>=0&&(index===0||value>=times[index-1])),"Invalid phase order or timing");
 assert(Number.isFinite(clock?.visibleEditorMs)&&clock.visibleEditorMs>=0,"Missing visible editor time");
 return {visibleEditorNavigationMs:clock.visibleEditorMs,driverNavigationToFirstPencilGestureMs:times[4]-times[0],driverNavigationToFirstPencilLayerMs:times[6]-times[0],gestureReleaseToLayerMs:times[6]-times[5],gestureStartToLayerMs:times[6]-times[4],gestureReleaseToFrameAfterLayerMs:times[7]-times[5]};
}

/** 🧭️ Refuses results crossing a navigation or produced by a hidden document. */
export function firstPencilDocumentV1(doc){
 assert(doc.navigations===1&&Number.isFinite(doc.timeOrigin)&&doc.timeOrigin>0&&doc.timeOrigin===doc.endTimeOrigin&&doc.navigationType==='navigate'&&doc.visibilityState==='visible','Measured document changed or is not visible');
 assert(Number.isFinite(doc.devicePixelRatio)&&doc.devicePixelRatio>0&&Number.isFinite(doc.viewport?.width)&&doc.viewport.width>0&&Number.isFinite(doc.viewport?.height)&&doc.viewport.height>0,'Invalid viewport or device scale');
}

/** 🖊️ Brackets one nonzero pencil gesture and its first layer projection. */
export async function firstPencilGestureV1(port,points){
 assert(Array.isArray(points)&&points.length>=2&&points.every(point=>Array.isArray(point)&&point.length===2&&point.every(Number.isFinite))&&points.some(point=>point[0]!==points[0][0]||point[1]!==points[0][1]),'Nonzero pencil path required');
 await port.move(points[0]);await port.note('gesture-start');await port.down();
 try{for(const point of points.slice(1))await port.move(point,6);}finally{await port.up();}
 await port.note('gesture-release');await port.layers(1);await port.note('pencil-layer-published');
}

/** 🎨️ Requires the Draw surface's stylesheet-driven geometry at its first visible frame. */
export function firstPencilStylesV1(sample,requests,overflow=false){
 assert(!overflow&&!sample?.timingBufferFull,'Stylesheet observation overflow');
 assert(sample?.position==='relative'&&sample.containerType==='size'&&Number.isInteger(sample.activeSheets)&&sample.activeSheets>0,'First editor frame lacks required Draw surface styles');
 assert(Array.isArray(requests)&&Array.isArray(sample.completedStylesheets),'Missing stylesheet observations');
 const css=requests.filter(row=>row.resourceType==='stylesheet'||/\.css$/iu.test(new URL(row.url).pathname));
 return {position:sample.position,containerType:sample.containerType,activeSheets:sample.activeSheets,requestsObserved:css.length,completedAtFirstFrame:sample.completedStylesheets.length,requests:css,completedStylesheets:sample.completedStylesheets};
}
