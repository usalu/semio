/** 🧪️ Original SVG pixels, XML scalars and borrowed scenes survive genuine finite owner turns. */
import {test,expect,spyOn} from "bun:test";
import {PngEncodeJob} from "@semio-tech/framework/pixels/png/encode";
import type {PathSegment} from "@semio-tech/framework/2d";
import Ajv from "ajv";
import sharp from "sharp";
import {DOMParser} from "@xmldom/xmldom";
import {SvgWriteJob,type SvgWriteLimits,type SvgWriteProgress} from "../../🟦️.ts";
import law from "../📐️.json";
import schema from "../🔣️.json";
import rows from "../../🧪️tests/🧫️fixtures/🔣️.json";
import arcFilter from "../../🧪️tests/🧫️fixtures/corrected-arc-filter.json";
import arcConic from "../../🧪️tests/🧫️fixtures/corrected-arc-conic.json";
import {DocumentSceneJob} from "../../../../../../../../../../🧬️schema/🎬️scene/📋️prepare/🎟️owned/🟦️.ts";
import {ScenePlanCloseJob} from "../../../../../../../../../../🧬️schema/🎬️scene/🧹️retire/🟦️.ts";
import type {ScenePlanRead,ScenePlanNode} from "../../../../../../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🟦️.ts";
import {bank,close,conserved,projection} from "../../../../../../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🧪️tests/owned.test.ts";
import {drawingArtifactFixture,drawingLayersFixture} from "../../../../../../../../../../🧪️tests/🧫️fixtures/🟦️.ts";
import documents from "../../../../../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json";
import styles from "../../../../../../../../../../✏️editor/🎮️commands/📤️export-document/🧪️tests/🧫️fixtures/🎨️styles/🔣️.json";
const limits:SvgWriteLimits={viewBox:[0,0,2,1],maxOutputBytes:65536,maxWork:1e9};
const zero={copiedItems:0,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0};
function finish(job:SvgWriteJob,w:ReturnType<typeof bank>,quantum=1,onTurn?:(value:SvgWriteProgress,cpu:number,receipt:{copiedItems:number;copiedBytes:number;retainedCapacityBytes:number;releasedBytes:number},before:number)=>void){let previous=0;for(let turn=0;turn<2000000;turn++){const actual=w.run(job,work=>job.advance(quantum,work),quantum),value=actual.result;onTurn?.(value,actual.cpu,actual.work.receipt,previous);expect(value.work-previous).toBeGreaterThanOrEqual(0);expect(value.work-previous).toBeLessThanOrEqual(quantum);previous=value.work;if(value.done){const output=job.result();return Buffer.concat(Array.from({length:output.length},(_,at)=>{const page=output.at(at);if(page===undefined)throw Error("Original SVG output page missing");expect(page.length).toBeLessThanOrEqual(law.pageBytes);return Buffer.from(page);}));}}throw Error("SVG finite turns exhausted");}
function retire(job:SvgWriteJob,w:ReturnType<typeof bank>){const moved=job.intoRetirement();close(moved.job,w);if(moved.output!==null)close(moved.output,w);return moved.output!==null;}
const path=(id='i<&"🙂'):ScenePlanRead=>({assets:[],nodes:[{id,sourcePath:[0],lockedAncestors:0,groups:[],transform:[1,0,0,1,0,0],visible:true,opacity:1,blendMode:"normal",content:{kind:"path",segments:[{kind:"move",to:[0,0]},{kind:"line",to:[1,0]},{kind:"close"}] satisfies PathSegment[],fillRule:"nonzero",fill:{kind:"solid",color:[0,0,0,1]},stroke:null}}] satisfies ScenePlanNode[]});
test("funded SVG preserves all original six Sharp cases through real borrowed scene pages",async()=>{expect(new Ajv({strict:true}).compile(schema)(law)).toBe(true);expect(law.sourceCases).toEqual(rows.map(row=>row.styles||row.source));for(const row of rows)for(const quantum of law.quanta){const source=documents.find(value=>value.name===row.source);if(source===undefined)throw Error("Original SVG authored source missing");const style=styles.find(value=>value.name===row.styles),document={...drawingArtifactFixture(source.document),layers:drawingLayersFixture(style?.layers??source.document.layers)},before=structuredClone(document),w=bank(),prepare=new DocumentSceneJob(document,{...source.limits,maxNodes:16},1e7);for(let at=0;at<2000000;at++)if(w.run(prepare,work=>prepare.advance(quantum,work),quantum).result.done)break;const ready=prepare.intoRetirement();close(ready.job,w);if(ready.output===null)throw Error("Original SVG real scene absent");const plan=ready.output.borrow(),original=projection(plan),job=new SvgWriteJob(plan,{viewBox:[row.viewBox[0]!,row.viewBox[1]!,row.viewBox[2]!,row.viewBox[3]!],maxOutputBytes:row.maxOutputBytes,maxWork:row.maxWork}),svg=finish(job,w,quantum),pixels=await sharp(svg).ensureAlpha().raw().toBuffer();expect(pixels.length).toBe(row.expected.length);for(let at=0;at<pixels.length;at++)expect(Math.abs(pixels[at]!-row.expected[at]!)).toBeLessThanOrEqual(row.channelTolerance);expect(new DOMParser().parseFromString(svg.toString(),"image/svg+xml").documentElement?.localName).toBe("svg");expect(retire(job,w)).toBe(true);expect(projection(plan)).toBe(original);expect(document).toEqual(before);close(new ScenePlanCloseJob(ready.output),w);conserved(w);}},120000);
function observeImage(job:SvgWriteJob,w:ReturnType<typeof bank>){let calls=0,moves=0,previousCalls=0,previousMoves=0,saw=false;const advance=PngEncodeJob.prototype.advance,retire=PngEncodeJob.prototype.intoRetirement,run=spyOn(PngEncodeJob.prototype,"advance").mockImplementation(function(this:PngEncodeJob,items:number,work:Parameters<PngEncodeJob["advance"]>[1]){calls++;return advance.call(this,items,work);}),close=spyOn(PngEncodeJob.prototype,"intoRetirement").mockImplementation(function(this:PngEncodeJob){moves++;return retire.call(this);});try{const bytes=finish(job,w,1,(value,cpu,receipt,before)=>{if(moves!==previousMoves){expect(moves-previousMoves).toBe(1);expect(calls).toBe(previousCalls);expect(value.work).toBe(before);expect(cpu).toBe(1);expect(receipt).toEqual({copiedItems:1,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0});saw=true;}previousCalls=calls;previousMoves=moves;});expect(saw).toBe(true);return bytes;}finally{run.mockRestore();close.mockRestore();}}
test("funded SVG image PNG output preserves the actual caller pixel bytes",async()=>{const pixels=new Uint8Array([255,0,0,255,0,0,255,128]),image={width:2,height:1,pixels},plan:ScenePlanRead={assets:[{id:"image",image}],nodes:[{id:"i",sourcePath:[0],lockedAncestors:0,groups:[],transform:[1,0,0,1,0,0],visible:true,opacity:1,blendMode:"normal",content:{kind:"image",asset:"image",width:2,height:1}}] satisfies ScenePlanNode[]},before=projection(plan),w=bank(),job=new SvgWriteJob(plan,limits),svg=observeImage(job,w),xml=new DOMParser().parseFromString(svg.toString(),"image/svg+xml"),href=xml.getElementsByTagName("image")[0]?.getAttribute("xlink:href");if(href===null||href===undefined)throw Error("Actual SVG image source absent");expect(Array.from(await sharp(Buffer.from(href.slice(href.indexOf(",")+1),"base64")).ensureAlpha().raw().toBuffer())).toEqual(Array.from(pixels));retire(job,w);expect(plan.assets.at(0)?.image.pixels).toBe(pixels);expect(projection(plan)).toBe(before);conserved(w);});
test("funded SVG preserves XML Unicode and rejects unresolved content without draining its borrowed scene",()=>{const plan=path(),before=projection(plan),w=bank(),job=new SvgWriteJob(plan,limits),xml=new DOMParser().parseFromString(finish(job,w).toString(),"image/svg+xml");expect(xml.getElementsByTagName("g")[0]?.getAttribute("data-layer-id")).toBe('i<&"🙂');retire(job,w);expect(projection(plan)).toBe(before);conserved(w);const node=plan.nodes.at(0);if(node===undefined)throw Error("Original SVG node absent");const unresolved:ScenePlanRead={assets:[],nodes:[{...node,content:{kind:"text",fontFamily:"anta",content:"Original 😀",x:4,y:5,size:10,fillRule:"nonzero",fill:null,stroke:null}}] satisfies ScenePlanNode[]},original=projection(unresolved),other=bank(),bad=new SvgWriteJob(unresolved,limits);expect(()=>finish(bad,other)).toThrow(/resolved/);expect(retire(bad,other)).toBe(false);expect(projection(unresolved)).toBe(original);conserved(other);});
test("funded SVG actual positive demands deny without effects and output release stays caller owned",()=>{const w=bank(),source=path(),before=projection(source),job=new SvgWriteJob(source,limits),seen=new Set<string>();let done=false;for(let at=0;!done&&at<2000000;at++){const d=job.nextWorkDemand();if(!seen.has("capacity")&&d.capacityBytes===0){w.run(job,work=>job.advance(1,work),1,{maximumCapacityBytes:0});continue;}for(const[axis,key,value]of[["items","maximumItems",1],["copy","maximumCopyBytes",d.copyBytes],["capacity","maximumCapacityBytes",d.capacityBytes],["depth","maximumDepth",d.depth]]as const){if(value===0||seen.has(axis))continue;for(let repeat=0;repeat<3;repeat++){const denied=w.run(job,work=>job.advance(1,work),1,{[key]:value-1});expect(denied.cpu).toBe(0);expect(denied.work.receipt).toEqual(zero);}seen.add(axis);}done=w.run(job,work=>job.advance(1,work)).result.done;}expect(done).toBe(true);const moved=job.intoRetirement();close(moved.job,w);if(moved.output===null)throw Error("Actual SVG page owner missing");const output=moved.output;for(let at=0;!output.terminalIsEmpty()&&at<2000000;at++){const d=output.nextDemand();if(!seen.has("release")&&d.releaseBytes===0){w.run(output,work=>output.advance(1,work),1,{maximumReleaseBytes:0});continue;}if(d.releaseBytes>0&&!seen.has("release")){for(let repeat=0;repeat<3;repeat++){const denied=w.run(output,work=>output.advance(1,work),1,{maximumReleaseBytes:d.releaseBytes-1});expect(denied.result.done).toBe(false);expect(denied.cpu).toBe(0);expect(denied.work.receipt).toEqual(zero);}seen.add("release");}w.run(output,work=>output.advance(1,work));}expect([...seen].sort()).toEqual([...law.deniedAxes].sort());expect(projection(source)).toBe(before);conserved(w);});
test("funded SVG cancellation and capacity failures keep private bytes for funded cleanup",()=>{for(const stop of[0,1,7,40]){const w=bank(),source=path(),before=projection(source),job=new SvgWriteJob(source,limits);for(let at=0;at<stop;at++)w.run(job,work=>job.advance(1,work));job.cancel();expect(()=>job.result()).toThrow();expect(retire(job,w)).toBe(false);expect(projection(source)).toBe(before);conserved(w);}for(const patch of[{maxOutputBytes:64},{maxWork:1},{viewBox:[0,0,0,1]as const}]){const w=bank(),source=path(),before=projection(source),job=new SvgWriteJob(source,{...limits,...patch});expect(()=>finish(job,w)).toThrow();expect(retire(job,w)).toBe(false);expect(projection(source)).toBe(before);conserved(w);}});
test("exact SVG semantic completion permits only genuine completed-work custody at every original quantum",()=>{function done(job:SvgWriteJob,w:ReturnType<typeof bank>,quantum=1){let work=0,complete=false;for(let at=0;!complete&&at<2000000;at++){const p=w.run(job,ledger=>job.advance(quantum,ledger),quantum).result;work=p.work;complete=p.done;}expect(complete).toBe(true);return work;}let maximum=0;{const w=bank(),job=new SvgWriteJob(path(),limits);maximum=done(job,w);retire(job,w);conserved(w);}for(const quantum of law.quanta){const w=bank(),job=new SvgWriteJob(path(),{...limits,maxWork:maximum});expect(done(job,w,quantum)).toBe(maximum);retire(job,w);conserved(w);}const w=bank(),job=new SvgWriteJob(path(),{...limits,maxWork:maximum-1});expect(()=>done(job,w)).toThrow("drawing.export.svg-work-limit-exceeded");job.cancel();expect(retire(job,w)).toBe(false);conserved(w);});

test("SVG blur covers the painted sweep of an arc whose radii require correction", async () => {
  const base = path().nodes.at(0)!;
  const source: ScenePlanRead = { assets: [], nodes: [{
    ...base,
    groups: [{ id: "blurred", opacity: 1, blendMode: "normal", effect: { blur: 1 } }],
    content: { kind: "path", segments: arcFilter.segments as PathSegment[], fillRule: "nonzero", fill: { kind: "solid", color: [0, 0, 0, 1] }, stroke: null },
  }] };
  const w = bank(), job = new SvgWriteJob(source, { ...limits, viewBox: arcFilter.viewBox as [number, number, number, number] });
  try {
    const svg = finish(job, w);
    const pixels = await sharp(svg).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    const [x, y] = arcFilter.sample as [number, number];
    const sample = (y * pixels.info.width + x) * 4;
    expect(Array.from(pixels.data.subarray(sample, sample + 4))).toEqual(arcFilter.rgba);
    const filter = new DOMParser().parseFromString(svg.toString(), "image/svg+xml").getElementsByTagName("filter")[0]!;
    expect(["x", "y", "width", "height"].map(key => Number(filter.getAttribute(key)))).toEqual(arcFilter.filter);
  } finally { retire(job, w); conserved(w); }
});

test("SVG conic paint does not tile inside a radius-corrected arc", async () => {
  const base = path().nodes.at(0)!;
  const segments = arcConic.segments as PathSegment[];
  const [rx, ry] = arcConic.explicitRadii as [number, number];
  const explicit = segments.map(segment => segment.kind === "arc" ? { ...segment, rx, ry } : segment);
  const render = (segments: PathSegment[]) => {
    const source: ScenePlanRead = { assets: [], nodes: [{
      ...base,
      content: { kind: "path", segments, fillRule: "nonzero", fill: arcConic.fill as Extract<ScenePlanNode["content"], { kind: "path" }>["fill"], stroke: null },
    }] };
    const w = bank(), job = new SvgWriteJob(source, { ...limits, viewBox: arcConic.viewBox as [number, number, number, number] });
    try { return finish(job, w); } finally { retire(job, w); conserved(w); }
  };
  const expected = await sharp(render(explicit)).ensureAlpha().raw().toBuffer();
  expect(Array.from(expected.subarray(0, 4))).toEqual(arcConic.rgba);
  const svg = render(segments);
  expect(await sharp(svg).ensureAlpha().raw().toBuffer()).toEqual(expected);
  const pattern = new DOMParser().parseFromString(svg.toString(), "image/svg+xml").getElementsByTagName("pattern")[0]!;
  expect(["x", "y", "width", "height"].map(key => Number(pattern.getAttribute(key)))).toEqual(arcConic.pattern);
});
