import { expect, test } from "vitest";
import { TEXTURE_SIGNATURE_BYTES, textureEncodingV1, textureFileEncodingV1 } from "../🔄️conversion/🖼️texture-encoding.ts";
import { resolveObjMaterialsV1 } from "../🔄️conversion/🖌️obj-materials.ts";
import images from "./🧫️fixtures/texture-files.json";
import fixture from "./🧫️fixtures/obj-companions.cases.json";
const encode = (s: string) => new TextEncoder().encode(s);
const obj = fixture.oracle.obj, mtl = fixture.oracle.mtl;
const png = Uint8Array.from(atob(fixture.oracle.textureBase64), c => c.charCodeAt(0));
const jpeg = Uint8Array.from(atob(images.baseline), c => c.charCodeAt(0));
const progressive = Uint8Array.from(atob(images.progressive), c => c.charCodeAt(0));
const files = () => [{name:"models/scene.obj",bytes:encode(obj)},{name:"models/surface.mtl",bytes:encode(mtl)},{name:"models/textures/checker.png",bytes:png}];
function run(rows = files(), limit = 8388608) { let it=resolveObjMaterialsV1(rows,limit); let step=it.next(); while(!step.done) step=it.next(); return step.value; }
test("selected oracle graph preserves material and image",()=>{const result=run(); expect(result.primary).toEqual(encode(obj)); for(const expected of fixture.oracle.expected.materials){let material=result.materials.get(expected.name)!; expect(material.baseColor).toEqual([...expected.rgb,expected.alpha]); if(expected.texture) {expect(material.image?.path).toBe("models/"+expected.texture);expect(material.image?.bytes).toEqual(png);expect(material.image?.mediaType).toBe("image/png");}}});
test("unsafe, incomplete and unsupported graphs refuse",()=>{const invalid=[ [...files(),files()[0]!], files().slice(0,2), [...files(),{name:"models/other.png",bytes:png}], [{name:"../scene.obj",bytes:encode(obj)},...files().slice(1)], [{name:"models/scene.obj",bytes:encode(obj.replace("painted","missing"))},...files().slice(1)], [files()[0]!,{...files()[1]!,bytes:encode(mtl.replace("map_Kd textures","map_Kd -s 1 textures"))},files()[2]!], [files()[0]!,{...files()[1]!,bytes:encode(mtl+"bump textures/checker.png\n")},files()[2]!] ]; for(const row of invalid) expect(()=>run(row)).toThrow(); expect(()=>run(files(), 4)).toThrow(); expect(()=>run([{name:"CON.obj",bytes:encode(obj)},...files().slice(1)])).toThrow();});

test("literal nested paths, defaults and inverse transparency",()=>{const rows=[{name:"model/part.obj",bytes:encode("mtllib surfaces/my paint.mtl\nusemtl A\n")},{name:"model/surfaces/my paint.mtl",bytes:encode("newmtl A\nTr 0.25\nmap_Kd img/p%20x.jpg\n")},{name:"model/surfaces/img/p%20x.jpg",bytes:jpeg}];const m=run(rows).materials.get("A")!;expect(m.baseColor).toEqual([1,1,1,0.75]);expect(m.image?.mediaType).toBe("image/jpeg");expect(m.image?.path).toBe(rows[2]!.name);});
test("duplicate properties, collisions, incomplete statements and invalid images refuse",()=>{const badMtl=["newmtl painted\nKd 1 1 1\nKd 0 0 0\n","newmtl painted\nd 1\nTr 0\n","newmtl painted\nKd NaN 0 0\n","newmtl painted\nmap_Kd textures/checker.png\\"]; for(const m of badMtl) expect(()=>run([files()[0]!,{...files()[1]!,bytes:encode(m)},files()[2]!])).toThrow(); expect(()=>run([...files(),{name:"models/e\u0301.png",bytes:png},{name:"models/é.png",bytes:png}])).toThrow();expect(()=>run([files()[0]!,files()[1]!,{...files()[2]!,bytes:new Uint8Array([0])}])).toThrow();});
test("long input yields progress and validates continued declarations",()=>{const rows=[{name:"x.obj",bytes:encode("# comment\n".repeat(5000)+"mtllib a\\\n.mtl\nusemtl a\n")},{name:"a .mtl",bytes:encode("newmtl a\nKd 1 0 0\n")}];const it=resolveObjMaterialsV1(rows,8388608);let previous=0, step=it.next(), count=0;while(!step.done){expect(step.value).toBeGreaterThanOrEqual(previous);previous=step.value;count++;step=it.next();}expect(count).toBeGreaterThan(1);expect(step.value.materials.get("a")?.baseColor).toEqual([1,0,0,1]);});

test("common numeric material statements preserve the preview inputs and refuse malformed data", () => {
  const withStatements = (statements: string) => {
    const [primary, library, texture] = files();
    return [primary!, { ...library!, bytes: encode(mtl.replace("newmtl painted\n", "newmtl painted\n" + statements + "\n")) }, texture!];
  };
  const phong = fixture.oracle.phong;
  const painted = run(withStatements(phong.statements.join("\n"))).materials.get("painted");
  expect(painted?.emissive).toEqual(phong.emissive);
  expect(painted?.baseColor).toEqual([0.2, 0.4, 0.6, 0.4]);
  for (const invalid of phong.invalid) expect(() => run(withStatements(invalid))).toThrow("model.malformed");
});

test("clamp options accept on and off and reject malformed paths or values",()=>{
  const sample=fixture.oracle.clamp;
  for(const value of sample.invalid){const rows=files();rows[1]={...rows[1]!,bytes:encode("newmtl painted\nmap_Kd "+value+"\nnewmtl plain\n")};expect(()=>run(rows)).toThrow("model.malformed");}
  const rows=files();rows[0]={...rows[0]!,bytes:encode(sample.obj)};rows[1]={...rows[1]!,bytes:encode(sample.mtl)};const materials=run(rows).materials;expect(materials.get("painted")?.image?.clamp).toBe(true);expect(materials.get("plain")?.image?.clamp).toBe(false);expect(materials.get("default")?.image?.clamp).toBeUndefined();
  const spaced=[{name:"part.obj",bytes:encode("mtllib paint.mtl\nusemtl A\n")},{name:"paint.mtl",bytes:encode("newmtl A\nmap_Kd -clamp on my texture.png\n")},{name:"my texture.png",bytes:png}];expect(run(spaced).materials.get("A")?.image?.path).toBe("my texture.png");
});

 test("texture signature must match the selected extension and be complete", () => {
  const [primary, library, texture] = files();
  expect(() => run([primary!, library!, { ...texture!, bytes: new Uint8Array([137, 80, 78, 71, 13, 10, 26]) }])).toThrow("model.malformed");
  expect(() => run([primary!, library!, { ...texture!, bytes: new Uint8Array([255, 216, 255, 217]) }])).toThrow("model.malformed");
  const jpegLibrary = { ...library!, bytes: encode(mtl.replace("checker.png", "checker.jpg")) };
  expect(() => run([primary!, jpegLibrary, { name: "models/textures/checker.jpg", bytes: new Uint8Array([255, 216, 255]) }])).toThrow("model.malformed");
});

test("bounded texture prefixes preserve PNG and JPEG detection", () => {
  expect(TEXTURE_SIGNATURE_BYTES).toBe(8);
  expect(textureEncodingV1(png.subarray(0, TEXTURE_SIGNATURE_BYTES))).toBe("image/png");
  expect(textureEncodingV1(new Uint8Array([255, 216, 255, 217]).subarray(0, TEXTURE_SIGNATURE_BYTES))).toBe("image/jpeg");
  expect(textureEncodingV1(png.subarray(0, 7))).toBeUndefined();
  expect(textureEncodingV1(new Uint8Array([255, 216, 255]))).toBeUndefined();
});

test("whole image framing rejects truncation beyond a valid prefix", () => {
  expect(textureFileEncodingV1(png)).toBe("image/png");
  expect(textureFileEncodingV1(png.subarray(0, png.length - 1))).toBeUndefined();
  expect(textureFileEncodingV1(jpeg)).toBe("image/jpeg");
  expect(textureFileEncodingV1(progressive)).toBe("image/jpeg");
  expect(textureFileEncodingV1(new Uint8Array([255, 216, 255, 217]))).toBeUndefined();
  expect(textureFileEncodingV1(jpeg.subarray(0, jpeg.length - 2))).toBeUndefined();
  const invalidLength = jpeg.slice(); invalidLength[4] = 255; invalidLength[5] = 255;
  expect(textureFileEncodingV1(invalidLength)).toBeUndefined();
  const missingScan = jpeg.slice(); const scan = missingScan.findIndex((v, i) => v === 255 && missingScan[i + 1] === 218);
  expect(scan).toBeGreaterThan(0); missingScan[scan + 1] = 217;
  expect(textureFileEncodingV1(missingScan)).toBeUndefined();
  expect(textureFileEncodingV1(new Uint8Array([255, 216, 255, 224]))).toBeUndefined();
});
