/** 🔢️ The fill tick fixture obeys the payload schema, and its bit-packed cell codes decode with an independent decoder. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json";
import tick from "./🧫️fixtures/🎞️partial-tick.json";
import parts from "./🧫️fixtures/🎞️parts.json";
import bursts from "./🧫️fixtures/🎞️bursts.json";
import changedCells from "./🧫️fixtures/🎞️changed-cells.json";
import selection from "../../../../../🎮️commands/🎯️cell-selection/🧪️tests/🧫️fixtures/🔣️.json";

const ALPHABET="ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const unpack=(text:string,width:number,count:number)=>{
 const bits=[...text].reduceRight((all,symbol)=>(all<<6n)|BigInt(ALPHABET.indexOf(symbol)),0n),mask=(1n<<BigInt(width))-1n;
 return Array.from({length:count},(_,index)=>Number((bits>>BigInt(index*width))&mask));
};

test("the grid3d fill tick fixture is a valid payload",()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 expect(validate(tick)).toBe(true);
 expect(validate({...tick,cells:undefined})).toBe(false);
});

test("the grid3d cell codes decode outside the Rust packer",()=>{
 for(const row of selection.codes)expect(unpack(row.text,row.width,row.codes.length)).toEqual(row.codes);
 const codes=unpack(tick.cells,3,tick.count);
 expect(codes.filter(code=>code>=2&&code<2+tick.tiles.length).length).toBe(tick.decided);
});

test("a changed cell rewrites only its own code", () => {
  const alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  for (const vector of changedCells) {
    const width = BigInt((2 * vector.tiles).toString(2).length);
    const codes = Array<number>(vector.count).fill(vector.initial);
    for (const [index, code] of vector.changes) codes[index] = code;
    const window = codes.slice(vector.first, vector.first + vector.length);
    const bits = window.reduce((all, code, index) => all | (BigInt(code) << (BigInt(index) * width)), 0n);
    const text = Array.from({ length: Math.ceil((window.length * Number(width)) / 6) }, (_, index) => alphabet[Number((bits >> (6n * BigInt(index))) & 63n)]).join("");
    expect(text).toBe(vector.cells);
  }
});

test("a large result is sent in equal runs that cover every cell once", () => {
  for (const vector of parts.runs) {
    let next = 0;
    for (const [first, count] of vector.runs) {
      expect(first).toBe(next);
      expect(Math.ceil((count * vector.width) / 6)).toBeLessThanOrEqual(vector.limit);
      next += count;
    }
    expect(next).toBe(vector.total);
    expect(new Set(vector.runs.slice(0, -1).map(([, count]) => count)).size).toBeLessThanOrEqual(1);
  }
});

test("a tick gathers a twenty-fourth of the open cells, at least one",()=>{
 for(const row of bursts)expect(row.burst).toBe(Math.max(1,Number(BigInt(row.openCells)/24n)));
});
