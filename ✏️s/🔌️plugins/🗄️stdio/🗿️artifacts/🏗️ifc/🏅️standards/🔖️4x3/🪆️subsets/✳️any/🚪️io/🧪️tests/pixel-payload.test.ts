/** 🖼️ Bounded IFC RGBA pixels agree with an independent PNG codec. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {PNG} from "pngjs";
import expected from "./pixel-payload-cases.json";
import {parseIfc4x3Step} from "../step.ts";
import {decodeIfc4x3PixelTexture} from "../pixel-texture.ts";
const source=async()=>parseIfc4x3Step(await readFile(new URL("../../🧪️fixtures/official/tessellation-with-pixel-texture.ifc",import.meta.url),"utf8"));
test("declared IFC pixel payload survives independent PNG encode and decode",async()=>{
 const snapshot=await source(),before=structuredClone(snapshot),out=await decodeIfc4x3PixelTexture(snapshot,BigInt(expected.textureId));expect(out.artifact).toBeDefined();const image=out.artifact!;
 expect([image.width,image.height,image.components]).toEqual([expected.width,expected.height,expected.components]);expect(image.transformId).toBe(BigInt(expected.transformId));expect([image.repeatS,image.repeatT]).toEqual([true,true]);expect([...image.rgba.slice(0,4)]).toEqual(expected.firstPixel);
 const png=new PNG({width:image.width,height:image.height});png.data=Buffer.from(image.rgba);const decoded=PNG.sync.read(PNG.sync.write(png));expect(decoded.data.equals(Buffer.from(image.rgba))).toBe(true);expect(snapshot).toEqual(before);
});
test("pixel cancellation propagates",async()=>{const signal=AbortSignal.abort();await expect(decodeIfc4x3PixelTexture(await source(),57n,{signal})).rejects.toThrow();});

test("unsupported components, malformed binary and excess byte grants refuse without partial pixels",async()=>{
 const snapshot=await source(),row=snapshot.entities.find(entity=>entity.id===57n)!;
 row.args[7]={kind:"integer",value:3n};expect((await decodeIfc4x3PixelTexture(snapshot,57n)).fidelity).toBe("unsupported");row.args[7]={kind:"integer",value:4n};
 const pixels=row.args[8];if(pixels?.kind!=="aggregate")throw Error("fixture shape");const original=pixels.value[0]!;pixels.value[0]={kind:"binary",value:"1000000FF"};expect((await decodeIfc4x3PixelTexture(snapshot,57n)).fidelity).toBe("unsupported");pixels.value[0]=original;
 const result=await decodeIfc4x3PixelTexture(snapshot,57n,{maxValues:100000});expect(result.fidelity).toBe("unsupported");expect(result.artifact).toBeUndefined();
});
