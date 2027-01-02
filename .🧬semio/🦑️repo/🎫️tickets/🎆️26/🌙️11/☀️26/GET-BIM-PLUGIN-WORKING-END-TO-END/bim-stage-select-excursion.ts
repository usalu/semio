export function stageLane(raw:string):string {
 const type="export type CanvasPointerGestureLane = GestureSampleLaneV1<CanvasPointerSample, CanvasPointerExtra>;";
 const nextType="export type CanvasPointerGestureLane = GestureSampleLaneV1<CanvasPointerSample, CanvasPointerExtra> & { readonly offerThreshold: (sample: CanvasPointerSample) => void };";
 if(!raw.includes(type))throw Error("lane type drift");
 let s=raw.replace(type,nextType);
 const start=s.indexOf('          const send = (samples: readonly CanvasPointerSample[]) => {'),end=s.indexOf('          const samples = item.samples;',start);
 if(start<0||end<0)throw Error("send function drift");
 const send=s.slice(start,end).replace(/^          /gm,"  ");
 s=s.slice(0,start)+s.slice(end);
 const anchor="  return createGestureSampleLaneV1<CanvasPointerSample, CanvasPointerExtra>({";
 if(!s.includes(anchor))throw Error("lane creation drift");
 s=s.replace(anchor,send+"  const lane = createGestureSampleLaneV1<CanvasPointerSample, CanvasPointerExtra>({");
 const close="  });\n}\n//#endregion CanvasPointerGestureLane";
 if(!s.includes(close))throw Error("lane end drift");
 return s.replace(close,"  });\n  return Object.assign(lane, { offerThreshold: (sample: CanvasPointerSample) => lane.after(() => send([sample])) });\n}\n//#endregion CanvasPointerGestureLane");
}
export function stageSession(raw:string):string {
 const field="  private travelled = false;";
 const reset="    this.travelled = false;\n    this.gestureCounter += 1;";
 const offer="    if (pressed || this.wantsHover()) this.lane?.offer(this.lastSample);";
 if(!raw.includes(field)||!raw.includes(reset)||!raw.includes(offer))throw Error("session drift");
 return raw.replace(field,field+"\n  private selectionThresholdPending = false;").replace(reset,"    this.travelled = false;\n    this.selectionThresholdPending = button === 0 && this.interaction.utility === \"select\";\n    this.gestureCounter += 1;").replace(offer,`    if (pressed && this.selectionThresholdPending && Math.hypot(x - this.pressAt.x, y - this.pressAt.y) > CANVAS_PAN_DRAG_THRESHOLD_PX) {
      this.selectionThresholdPending = false;
      this.lane?.offerThreshold(this.lastSample);
    } else if (pressed || this.wantsHover()) this.lane?.offer(this.lastSample);`);
}
