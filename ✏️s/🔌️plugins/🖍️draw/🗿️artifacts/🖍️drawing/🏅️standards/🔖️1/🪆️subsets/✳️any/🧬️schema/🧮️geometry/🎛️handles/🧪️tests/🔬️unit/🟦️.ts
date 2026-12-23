/** 🎛️ Handle gestures are absolute world transforms with stable anchors. */
import {expect,test} from "bun:test";
import {Matrix3,Vector2} from "three";
import {handleMatrix,handlePoints,hitHandle,skewMatrix} from "../../🟦️.ts";
import skews from "../../../../../🧪️tests/🧫️fixtures/🧮️geometry/📐️skew/🔣️.json";
import cases from "../../../../../🧪️tests/🧫️fixtures/🧮️geometry/🎛️handles/🔣️.json";
for (const sample of cases) test(`transform handle: ${sample.name}`,()=>{
  const actual=handleMatrix(sample.handle,sample.bounds as [number,number,number,number],sample.start as [number,number],sample.end as [number,number],sample.constrained,sample.centered)!;
  actual.forEach((value,index)=>expect(value).toBeCloseTo(sample.matrix[index]!,12));
  const [a,b,c,d,e,f]=actual,expected=sample.matrix;
  const output=new Vector2(7,13).applyMatrix3(new Matrix3().set(a,c,e,b,d,f,0,0,1));
  const oracle=new Vector2(7,13).applyMatrix3(new Matrix3().set(expected[0]!,expected[2]!,expected[4]!,expected[1]!,expected[3]!,expected[5]!,0,0,1));
  expect(output.x).toBeCloseTo(oracle.x,12);expect(output.y).toBeCloseTo(oracle.y,12);
});
test("handle hit radius stays constant across camera zoom",()=>{
  for (const zoom of [.25,1,4]) {
    const points=handlePoints([10,20,100,80],zoom);
    expect(hitHandle([10,20,100,80],[points[8]![0]+5/zoom,points[8]![1]],zoom)).toBe(8);
    expect(hitHandle([10,20,100,80],[points[8]![0]+20/zoom,points[8]![1]],zoom)).toBeNull();
  }
});


test("invalid handle input never publishes a matrix",()=>{
  for(const handle of [-1,1.5,9])expect(handleMatrix(handle,[0,0,10,10],[10,10],[20,20],false,false)).toBeNull();
  expect(handleMatrix(4,[0,0,10,10],[10,10],[Infinity,20],false,false)).toBeNull();
});

for (const sample of skews) test(`skew handle: ${sample.name}`,()=>{
  const actual=skewMatrix(sample.handle,sample.bounds as [number,number,number,number],sample.start as [number,number],sample.end as [number,number],sample.constrained,sample.centered)!;
  actual.forEach((value,index)=>expect(value).toBeCloseTo(sample.matrix[index]!,12));
  const [a,b,c,d,e,f]=actual,[x,y,w,h]=sample.bounds as [number,number,number,number];
  const horizontal=sample.handle===1||sample.handle===5;
  const kx=c,ky=b,pivot=[x+(sample.centered?.5:sample.handle===7?1:0)*w,y+(sample.centered?.5:sample.handle===1?1:0)*h] as const;
  const oracle=new Matrix3().makeTranslation(pivot[0],pivot[1]).multiply(new Matrix3().set(1,kx,0,ky,1,0,0,0,1)).multiply(new Matrix3().makeTranslation(-pivot[0],-pivot[1]));
  const point=new Vector2(horizontal?x+w:x,horizontal?y:y+h);
  const expected=point.clone().applyMatrix3(oracle),output=point.clone().applyMatrix3(new Matrix3().set(a,c,e,b,d,f,0,0,1));
  expect(output.x).toBeCloseTo(expected.x,12);expect(output.y).toBeCloseTo(expected.y,12);
});
test("only side handles skew",()=>{
  for(const handle of [0,2,4,6,8])expect(skewMatrix(handle,[0,0,10,10],[0,0],[5,5],false,false)).toBeNull();
});
