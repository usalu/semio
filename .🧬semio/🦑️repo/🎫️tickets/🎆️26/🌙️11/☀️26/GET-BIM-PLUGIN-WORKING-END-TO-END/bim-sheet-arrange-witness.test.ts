import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { sheetCroppedArrangeWitnessV1, sheetPaperMappingV1 } from "./bim-sheet-arrange-witness.ts";
import fixture from "./bim-sheet-arrange-witness.vectors.json";

test("four observed paper corners define a validated screen mapping", () => {
  using db = new Database(":memory:");
  const paper = fixture.paper as [number, number], map = sheetPaperMappingV1(fixture.corners, paper, fixture.surface);
  const projected = map.project(fixture.point);
  expect(projected).toEqual(fixture.screen);
  const row = db.query("SELECT ?1 + ?2 * ?3 AS x, ?4 + ?5 * ?3 AS y").get(60, 120, 2, 70, 80);
  expect(projected).toEqual(row);
  const altered = structuredClone(fixture.corners); altered[2]!.x -= 20;
  expect(() => sheetPaperMappingV1(altered, paper, fixture.surface)).toThrow();
  expect(() => map.project({x: 421, y: 1})).toThrow();
});

test("crop, selection, neighboring viewport and reopened scale remain exact", () => {
  const before = { viewports: { target: structuredClone(fixture.viewport), other: { ...fixture.viewport, view: "other" } } };
  const after = structuredClone(before); after.viewports.target.scale = 125;
  const good = structuredClone(after);
  expect(sheetCroppedArrangeWitnessV1(before, after, good, "target", ["target"]).afterScale).toBe(125);
  for (const mode of ["selection", "crop", "position", "other", "reopen", "scale"]) {
    const next = structuredClone(after), saved = structuredClone(good);
    if (mode === "crop") next.viewports.target.crop.min.x = 1;
    if (mode === "position") next.viewports.target.position.x = 21;
    if (mode === "other") next.viewports.other.scale = 200;
    if (mode === "reopen") saved.viewports.target.scale = 100;
    if (mode === "scale") next.viewports.target.scale = 100;
    expect(() => sheetCroppedArrangeWitnessV1(before, next, saved, "target", mode === "selection" ? ["other"] : ["target"]), mode).toThrow();
  }
});

test("raster paper witness refuses blank or cropped images", async () => {
  const { sheetPaperPixelsV1 } = await import("./bim-sheet-arrange-witness.ts");
  const width=500,height=400, image=new Uint8ClampedArray(width*height*4);
  for(let y=50;y<347;y++)for(let x=40;x<460;x++){const i=(y*width+x)*4;image[i]=image[i+1]=image[i+2]=image[i+3]=255;}
  expect(sheetPaperPixelsV1(image,width,height,[420,297])).toEqual([{x:40,y:50},{x:459,y:50},{x:459,y:346},{x:40,y:346}]);
  expect(()=>sheetPaperPixelsV1(new Uint8ClampedArray(image.length),width,height,[420,297])).toThrow();
  for(let y=50;y<347;y++)for(let x=0;x<40;x++){const i=(y*width+x)*4;image[i]=image[i+1]=image[i+2]=image[i+3]=255;}
  expect(()=>sheetPaperPixelsV1(image,width,height,[420,297])).toThrow();
});

test("preview change must touch the predicted held frame region", async () => {
  const { sheetChangedNearV1 } = await import("./bim-sheet-arrange-witness.ts");
  const width=100,height=100,a=new Uint8ClampedArray(width*height*4),b=a.slice(),center={x:50,y:50};
  b[(10*width+10)*4]=255;
  expect(sheetChangedNearV1(a,b,width,height,center,5)).toBe(0);
  b[(50*width+50)*4]=255;
  expect(sheetChangedNearV1(a,b,width,height,center,5)).toBe(1);
  expect(()=>sheetChangedNearV1(a,b,width,height,{x:1,y:1},5)).toThrow();
});

test("handle witness rejects a blue frame corner without the outward circular handle", async () => {
  const { sheetHandleArcV1 } = await import("./bim-sheet-arrange-witness.ts");
  const w=80,h=80,image=new Uint8ClampedArray(w*h*4),point={x:40,y:40};
  const blue=(x:number,y:number)=>{const i=(y*w+x)*4;image[i]=25;image[i+1]=115;image[i+2]=242;image[i+3]=255};
  for(let n=0;n<12;n++){blue(40-n,40);blue(40,40-n)}
  expect(sheetHandleArcV1(image,w,h,point,1)).toBe(false);
  for(const [x,y] of [[43,42],[42,43],[43,43],[44,42]])blue(x!,y!);
  expect(sheetHandleArcV1(image,w,h,point,1)).toBe(true);
});

test("trusted same-pointer Sheet press and move must remain held", async () => {
  const { sheetHeldPointerWitnessV1 } = await import("./bim-sheet-arrange-witness.ts");
  const down={kind:"down" as const,pointer:7,buttons:1,trusted:true,onSheet:true};
  const move={kind:"move" as const,pointer:7,buttons:1,trusted:true,onSheet:true};
  expect(()=>sheetHeldPointerWitnessV1([down,move])).not.toThrow();
  for(const change of [{kind:"up" as const,buttons:0},{pointer:8},{trusted:false},{onSheet:false}]){
    expect(()=>sheetHeldPointerWitnessV1([down,{...move,...change}])).toThrow();
  }
});

test("a panned paper cannot masquerade as a held preview", async () => {
  const { sheetPaperStillV1 } = await import("./bim-sheet-arrange-witness.ts");
  expect(()=>sheetPaperStillV1(fixture.corners,fixture.corners)).not.toThrow();
  expect(()=>sheetPaperStillV1(fixture.corners,fixture.corners.map(p=>({x:p.x+4,y:p.y})))).toThrow();
});
