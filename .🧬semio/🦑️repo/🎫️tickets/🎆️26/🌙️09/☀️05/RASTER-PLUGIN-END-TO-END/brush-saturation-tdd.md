# Stroke Sweep Saturation TDD Candidate

The 2,048-point browser gesture reached the rollover, but both inputs produced completion-unconfirmed and no changed asset appeared within 60 seconds. This is the ShellHost 30-second waiter watchdog, not a confirmed terminal guest fault. The guest receipt is still needed before attributing the stall to pixel work.

For `StrokeSweep::advance`, a segment coverage is a byte divided by 255, so it lies in [0,1] and 1 is exactly representable. Its max cannot change after reaching 1. Candidate source diff, subject to receipt and original-source digest review:

```diff
-                    while self.pixel_scan < segments.len() {
+                    while self.pixel_scan < segments.len() && self.pixel_coverage < 1.0 {
```

This changes neither per-segment accounting nor write reservations. On saturation, scan remains at the first sufficient segment; a work-boundary yield before painting retains both that cursor and 1.0, so the next turn skips the scan and still reserves the pixel work/write as before. If no segment saturates (including soft edges), every segment is scanned. Cancellation is still checked at each row/pixel boundary; the current per-segment scan checks work budget but not `should_stop`, which this diff does not alter. `PixelEditJob` is a distinct implementation at line 754 and stays exhaustive as an oracle.

The independently authored ticket `brush-saturation-oracle.ts` reconstructs the first 2,048 samples of `brush-cap-browser-fixture.json`, computes all segment coverages and source-over pixels, then roundtrips the output through Sharp. Run 20261213T055139944Z-80316-izsz7m estimates 3,121,334 row/segment tests unoptimized versus 490,313 saturated for hardness 1, and 2,212,977 saturated for hardness 0.35. Pixel commit work is additional. These are geometry estimates, not guest timings. Soft edge pixels (24,23) and (24,22) are [26,120,106,255] and [24,120,89,255]; a core pixel is [34,120,171,255], and a distant pixel is [23,120,80,255]. Bounds 600,000 and 2,400,000 include slack for pixel work and will fail the old sweep; verify actual runtime in the owned Rust test before accepting them.

Stage the language-neutral fixture under the pixels test fixtures, and add this direct-work regression to the existing Rust test suite before the source diff. The test compares every pixel to the separate exhaustive `PixelEditJob`, checks oracle colors, and exercises short work grants plus a graded selection including zero and partial coverage. The work bound applies only to the full-coverage pass. Fixture: `brush-cap-browser-fixture.json`, including `workCases`, `source`, `color`, `opacity`, and `brushSize`.

```rust
#[test]
fn saturated_stroke_sweep_bounds_work_without_changing_pixels() {
    let f: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/brush-cap.json")).unwrap();
    let number = |v:&serde_json::Value| v.as_f64().unwrap();
    let first = [number(&f["first"][0]),number(&f["first"][1])];
    let mut vertices = vec![first];
    for y in f["bandY"].as_array().unwrap().iter().map(number) {
        if vertices.last().unwrap()[1] != y { vertices.push([vertices.last().unwrap()[0],y]); }
        for pass in 0..f["passesPerBand"].as_u64().unwrap() {
            vertices.push([number(&f[if pass%2==0 {"right"} else {"left"}]),y]);
        }
    }
    let mut points = vec![vertices[0]];
    for pair in vertices.windows(2) {
        let [a,b] = [pair[0],pair[1]];
        let n = (((b[0]-a[0]).hypot(b[1]-a[1]))/number(&f["maximumStep"])).ceil() as usize;
        for i in 1..=n {
            let t=i as f64/n as f64;
            points.push([a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t]);
        }
    }
    points.truncate(f["expectedStreamPoints"].as_u64().unwrap() as usize);
    assert_eq!(points.len(),2048);
    let source_color=bytes(&f["source"]);let color=bytes(&f["color"]);
    let mut pixels=Vec::with_capacity(128*128*4);
    for _ in 0..128*128 { pixels.extend_from_slice(&source_color); }
    let source=RasterImage{width:128,height:128,pixels};
    let graded:Vec<u8>=(0..128*128).map(|i|[0,64,128,255][i%4]).collect();
    for row in f["workCases"].as_array().unwrap() {
        let operation=PixelOperation::Stroke(PixelBrush{
            points:points.clone(),size:number(&f["brushSize"]),opacity:number(&f["opacity"]),
            hardness:number(&row["hardness"]),color:[color[0],color[1],color[2],color[3]],erase:false,
        });
        for selection in [None,Some(graded.clone())] {
            let mut reference=PixelEditJob::new(source.clone(),operation.clone(),selection.clone()).unwrap();
            while !reference.advance(32768).unwrap().done {}
            let mut image=source.clone();let mut segments=Vec::new();
            let (sweep,_)=StrokeSweep::begin(&image,&operation,number(&f["brushSize"]),0,selection.is_some(),&mut segments).unwrap();
            let mut sweep=sweep.unwrap();let mut total=0_usize;
            loop {
                let done=sweep.advance(&mut image,None,&operation,&|i|selection.as_ref().map_or(255,|m|m[i]),&mut segments,257,4096,&mut||false);
                assert!(sweep.last_work_units()<=257);assert!(sweep.last_write_bytes()<=4096);
                total+=sweep.last_work_units();if done{break;}
            }
            assert_eq!(image,reference.into_result().unwrap());
            if selection.is_none() {
                assert!(total<=row["maxWork"].as_u64().unwrap() as usize,"{total}");
                for (x,y,expected) in [(24,23,bytes(&row["edge23"])),(24,22,bytes(&row["edge22"])),(10,115,source_color.clone())] {
                    let i=(y*128+x)*4;assert_eq!(&image.pixels[i..i+4],expected);
                }
            }
        }
    }
}
```

Add explicit small-grant and stop/resume checks around a saturating segment and a partially covered pixel. The existing suite already checks turn caps, but a stop exactly after saturation and before pixel write proves the new cursor condition does not spend work twice. Compare RGB brush, eraser and alpha brush with graded coverage. Do not claim this removes quadratic behavior for unsaturated soft edges or proves that guest completion meets the 30-second watchdog.

## Test Materialized

The neutral fixture and direct-work test are now in the owning framework pixels test package. The test compares complete pixels to the separate exhaustive PixelEditJob for hard/soft RGB, graded selection, eraser and alpha brush; it checks per-turn work/write grants and periodically yields through should_stop. It checks full-coverage work bounds and independent soft-edge/control probe colors from this fixture. Independent JavaScript plus Sharp roundtrip verified the exact owned fixture and thresholds in run 20261213T055400670Z-82149-6zphzg. The Rust test has not yet been run; producer source remains unchanged.

## Native red and green

The owning pixels companion ran the added fixture against the original sweep in 20261213T055810831Z-84752-x81fgt. Its independent pixel comparison reached the work assertion at 3,125,976 charged units and failed. The production change stops the inner scan at exact coverage 1.0, preserving bounds and the next pixel write grant. The 22 editing tests passed in 20261213T060036430Z-86897-nzvq66, including exact pixel parity for hard and soft strokes, eraser and alpha coverage, tight budgets and cooperative stop/resume. A follow-up React build is in flight.
