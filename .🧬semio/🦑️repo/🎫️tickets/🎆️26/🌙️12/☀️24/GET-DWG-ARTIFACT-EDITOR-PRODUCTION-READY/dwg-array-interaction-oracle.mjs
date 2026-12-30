import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
const {defaults,cases}=JSON.parse(await readFile((process.argv[2] ?? new URL("./dwg-array-interaction-cases.json",import.meta.url)),"utf8"));
const finite = value => {
  if(typeof value!=="number" && (typeof value!=="string" || !/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/.test(value.trim()))) throw "input";
  const n=Number(value); if(!Number.isFinite(n)) throw "input"; return n;
};
const count = (value,min) => {const n=finite(value);if(!Number.isInteger(n)||n<min||n>0xffffffff) throw "range";return n;};
const evaluate = row => {
  const payload=JSON.parse(row.payload), o={...defaults}; let action=row.action;
  try {
    if(row.route==="option") {
      assert.equal(action,"set-tool-option"); const {name,value}=payload;
      if(typeof value==="string" && value.trim()==="") return {expect:"noop",added:0};
      if(!["rows","columns","count"].includes(name)) throw "input";
      count(value,name==="count"?2:1); return {expect:"ok",added:0};
    }
    if(row.route==="typed") {
      assert.equal(action,"enter-input"); const [word,...args]=payload.text.trim().split(/\s+/);
      action=word==="array"?"array-rectangular":word==="arraypolar"?"array-polar":"unknown";
      if(action==="array-rectangular") {
        if(![0,2,4].includes(args.length)) throw "input";
        if(args.length){o.rows=count(args[0],1);o.columns=count(args[1],1);}
        if(args.length===4){o.rowSpacing=finite(args[2]);o.columnSpacing=finite(args[3]);}
      } else if(action==="array-polar") {
        if(args.length>2) throw "input"; if(args.length)o.count=count(args[0],2);if(args.length===2)o.angle=finite(args[1]);
      } else throw "input";
    } else {
      assert.equal(row.route,"named");
      for(const field of action==="array-rectangular"?["rows","columns"]:["count"]) if(Object.hasOwn(payload,field)) o[field]=count(payload[field],field==="count"?2:1);
      for(const field of action==="array-rectangular"?["rowSpacing","columnSpacing"]:["angle"]) if(Object.hasOwn(payload,field)) o[field]=finite(payload[field]);
    }
    if(action==="array-rectangular") {
      const cells=o.rows*o.columns;if(cells<2||cells>100000)throw "range";
      const copies=[];for(let y=0;y<o.rows;y++)for(let x=0;x<o.columns;x++)if(x||y)copies.push({translate:[x*o.columnSpacing,y*o.rowSpacing]});
      return {expect:"ok",added:copies.length,copies};
    }
    if(action!=="array-polar"||o.count>100000||o.angle===0||Math.abs(o.angle)>360+1e-9) throw "range";
    const step=Math.abs(o.angle)>=360-1e-9?o.angle/o.count:o.angle/(o.count-1);
    const copies=Array.from({length:o.count-1},(_,i)=>({rotateDegrees:(i+1)*step}));
    return {expect:"ok",added:copies.length,copies};
  } catch(error) {if(error!=="input"&&error!=="range")throw error;return {expect:error,added:0};}
};
for(const [i,row] of cases.entries()){const actual=evaluate(row);assert.equal(actual.expect,row.expect,`case ${i}: ${row.route} ${row.payload}`);assert.equal(actual.added,row.added,`case ${i} count`);if(row.copies)assert.deepEqual(actual.copies,row.copies,`case ${i} copies`);}
console.log(`validated ${cases.length} neutral array interaction cases`);
