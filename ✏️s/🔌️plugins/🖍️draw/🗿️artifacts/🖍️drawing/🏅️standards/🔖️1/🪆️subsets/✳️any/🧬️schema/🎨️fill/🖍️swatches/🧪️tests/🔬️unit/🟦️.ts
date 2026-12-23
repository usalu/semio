/** 🖍️ Document swatch laws over the shared fixture, with three.js as the independent hex oracle. */
import {expect,test} from "bun:test";
import {Color,SRGBColorSpace} from "three";
import {documentSwatches,type SwatchLayer} from "../../🟦️.ts";
import cases from "../../../../../🧪️tests/🧫️fixtures/🎨️fill/🖍️swatches/🔣️.json";

test("document swatches match the shared fixtures",()=>{
  for(const sample of cases) expect(documentSwatches(sample.layers as unknown as SwatchLayer[]),sample.name).toEqual(sample.swatches);
});

test("swatch text agrees with three.js",()=>{
  for(const sample of cases) for(const layer of sample.layers as unknown as SwatchLayer[]){
    const fill=layer.attributes?.fill;
    if(fill?.kind!=="solid") continue;
    const [r,g,b]=fill.color;
    expect(documentSwatches([{attributes:{fill}}])).toEqual([`#${new Color().setRGB(r,g,b,SRGBColorSpace).getHexString()}`]);
  }
});
