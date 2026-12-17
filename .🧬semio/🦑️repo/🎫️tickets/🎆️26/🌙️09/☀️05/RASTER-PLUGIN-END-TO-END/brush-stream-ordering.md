# Brush Stream Ordering Regression

The existing mounted test checks stream payloads but its dispatch resolves immediately. PaintStrokeWork reads the window transient captured at command intake. Each subsequent batch and the tail-only commit must await the preceding stream's published receipt.

Add after `strokeCalls` in the mounted selection-focus test. The first test fails on the current source because all three calls are dispatched before either receipt settles.

```tsx
test("stream publication precedes the next batch and the tail commit",async()=>{
  const releases:Array<(value:unknown)=>void>=[];
  const dispatch=vi.fn((action:string,args?:Record<string,unknown>)=>{
    if(action==="paintStroke"&&args?.phase==="stream")return new Promise(resolve=>releases.push(resolve));
    return Promise.resolve({kind:"applied"});
  });
  const canvas=strokeCanvas(dispatch);
  act(()=>{
    canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:20,clientY:50}));
    for(let step=1;step<=40;step++)canvas.dispatchEvent(new PointerEvent("pointermove",{bubbles:true,pointerId:1,button:0,clientX:20+step,clientY:50}));
    canvas.dispatchEvent(new PointerEvent("pointerup",{bubbles:true,pointerId:1,button:0,clientX:61,clientY:50}));
  });
  await waitFor(()=>expect(strokeCalls(dispatch)).toHaveLength(1));
  expect(strokeCalls(dispatch).map(row=>row.phase)).toEqual(["stream"]);
  await act(async()=>{releases[0]!({kind:"applied"});});
  await waitFor(()=>expect(strokeCalls(dispatch)).toHaveLength(2));
  expect(strokeCalls(dispatch).map(row=>row.phase)).toEqual(["stream","stream"]);
  await act(async()=>{releases[1]!({kind:"applied"});});
  await waitFor(()=>expect(strokeCalls(dispatch)).toHaveLength(3));
  const calls=strokeCalls(dispatch);
  expect(calls.map(row=>row.phase)).toEqual(["stream","stream","commit"]);
  expect(new Set(calls.map(row=>row.gesture)).size).toBe(1);
  expect(calls.map(row=>row.xs.length)).toEqual([16,16,10]);
  expect(new Set(calls.flatMap(row=>row.xs)).size).toBe(42);
});

test("cancel waits for the current stream and drops queued batches",async()=>{
  let release!:(value:unknown)=>void;
  const dispatch=vi.fn((action:string,args?:Record<string,unknown>)=>{
    if(action==="paintStroke"&&args?.phase==="stream")return new Promise(resolve=>{release=resolve;});
    return Promise.resolve({kind:"applied"});
  });
  const canvas=strokeCanvas(dispatch);
  act(()=>{
    canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:20,clientY:50}));
    for(let step=1;step<=40;step++)canvas.dispatchEvent(new PointerEvent("pointermove",{bubbles:true,pointerId:1,button:0,clientX:20+step,clientY:50}));
    canvas.dispatchEvent(new PointerEvent("pointercancel",{bubbles:true,pointerId:1,button:0,clientX:61,clientY:50}));
  });
  await waitFor(()=>expect(strokeCalls(dispatch)).toHaveLength(1));
  expect(strokeCalls(dispatch)[0]!.phase).toBe("stream");
  await act(async()=>{release({kind:"applied"});});
  await waitFor(()=>expect(strokeCalls(dispatch)).toHaveLength(2));
  expect(strokeCalls(dispatch).map(row=>row.phase)).toEqual(["stream","abort"]);
  expect(strokeCalls(dispatch)[1]!.gesture).toBe(strokeCalls(dispatch)[0]!.gesture);
});

for(const kind of ["refused","superseded"])test("a "+kind+" stream never commits an incomplete tail",async()=>{
  let release!:(value:unknown)=>void;
  const dispatch=vi.fn((action:string,args?:Record<string,unknown>)=>{
    if(action==="paintStroke"&&args?.phase==="stream")return new Promise(resolve=>{release=resolve;});
    return Promise.resolve({kind:"applied"});
  });
  const canvas=strokeCanvas(dispatch);
  act(()=>{
    canvas.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,button:0,clientX:20,clientY:50}));
    for(let step=1;step<=40;step++)canvas.dispatchEvent(new PointerEvent("pointermove",{bubbles:true,pointerId:1,button:0,clientX:20+step,clientY:50}));
    canvas.dispatchEvent(new PointerEvent("pointerup",{bubbles:true,pointerId:1,button:0,clientX:61,clientY:50}));
  });
  await waitFor(()=>expect(strokeCalls(dispatch)).toHaveLength(1));
  await act(async()=>{release({kind});});
  await waitFor(()=>expect(strokeCalls(dispatch).some(row=>row.phase==="abort")).toBe(true));
  expect(strokeCalls(dispatch).some(row=>row.phase==="commit")).toBe(false);
});
```

Candidate: keep a per-gesture queue with a synchronous first dispatch and one in-flight receipt; queue batches in sample order, preserving rollover and visual preview. On pointerup hold `run` pending while draining; submit the tail only after all published receipts succeed and the run signal and gesture scope remain valid. On cancellation, tool/layer/selection revision, refused/superseded/rejection, skip queued samples and commit, wait for the in-flight receipt, then dispatch a single abort for that gesture. Ensure cancellation after pointerup still owns the queue (currently `streamed.current=null` immediately), and unmount closes it. Report failure using existing status/error strings; handle rejected promises without unhandled rejections. Short one-shot and keyboard paths remain unchanged.

Before implementation verify the dispatch promise resolves only after window publication; a work-accepted receipt cannot be the fence. Also cover cancellation after pointerup, synchronous dispatch throws, rollover beyond the point cap, and a second gesture arriving during terminal cleanup. The closed-gesture protocol marker protects against late commands only if abort itself follows the last in-flight stream. Existing synchronous assertions about abort must await the abort if a real pending receipt exists. Exercise the language-agnostic stroke fixture and Sharp raster oracle in the integrated end-to-end law; this mounted test isolates scheduling, not pixel equality.

## Diagnostic Outcome

The mounted suite reproduced overlapping dispatches: four deferred-receipt tests failed and 80 existing tests passed in run 20261213T053009056Z-64361-i19nso. The isolated browser diagnostic 20261213T053041282Z-64736-ogzjbj serialized all three stream receipts and the commit; the visible asset still changed while Export PNG remained identical to baseline. Serialization alone does not explain the export failure. No production fence was implemented.
