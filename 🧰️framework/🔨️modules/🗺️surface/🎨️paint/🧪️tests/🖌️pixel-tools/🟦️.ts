/** 🧪️ Checks the pixel-tool gradient cases against d3-interpolate, independently of the Rust sampler. */
import {expect,test} from "bun:test";
import {interpolateNumber} from "d3-interpolate";
import fixture from "../🧫️fixtures/🖌️pixel-tools/🔣️.json";

test("gradient stop colours agree with d3-interpolate",()=>{
  for(const sample of fixture.gradient){
    const stops=sample.stops as [number,number[]][];
    const at=Math.round(Math.min(1,Math.max(0,sample.position))*65536);
    const next=stops.findIndex(stop=>stop[0]>=at);
    const [high,to]=stops[next<0?stops.length-1:next]!;
    const previous=next>0?stops[next-1]:undefined;
    const color=previous&&at<high?to.map((channel,index)=>Math.round(interpolateNumber(previous[1][index]!,channel)((at-previous[0])/(high-previous[0])))):to;
    expect(color).toEqual(sample.expected);
  }
});
