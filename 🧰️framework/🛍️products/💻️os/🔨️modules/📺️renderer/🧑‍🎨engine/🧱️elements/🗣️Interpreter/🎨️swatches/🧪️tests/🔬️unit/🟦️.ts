/** 🎨️ Recent colour laws over the shared fixture, with three.js as the independent colour parser. */
import {expect,test} from "bun:test";
import {Color} from "three";
import {parseRecentColors,rememberColor} from "../../../../../../../../../../🔨️modules/🖱️ui/🧱️elements/🎨️ColourPicker/🎨️swatches/🟦️.tsx";
import cases from "../🧫️fixtures/🔣️.json";

test("recent colours match the shared fixtures",()=>{
  for(const sample of cases){
    const next=rememberColor(sample.recent,sample.add);
    expect(next,sample.name).toEqual(sample.expected);
    expect(parseRecentColors(JSON.stringify(next)),sample.name).toEqual(sample.expected);
  }
});

test("stored swatches name the same colour as three.js reads",()=>{
  for(const sample of cases) for(const color of sample.expected) expect(`#${new Color(color).getHexString()}`).toBe(color);
});

test("unreadable storage holds no colours",()=>{
  for(const text of [null,"","{}","[1,2]","nonsense"]) expect(parseRecentColors(text)).toEqual([]);
});
