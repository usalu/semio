import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import fixture from "./page-hit-fixture.json";

type Rect = [number, number, number, number];
type Layout = { spread: boolean; cover: boolean };
const row = (i: number, n: number, l: Layout): [number, number] => {
  if (!l.spread) return [i, Math.min(i + 1, n)];
  if (l.cover && i === 0) return [0, Math.min(1, n)];
  const first = i - (i - Number(l.cover)) % 2;
  return [first, Math.min(first + 2, n)];
};
const contains = ([l,t,w,h]: Rect, x: number, y: number) => w > 0 && h > 0 && x >= l && x <= l+w && y >= t && y <= t+h;
function ordered(rects: Rect[], layout: Layout): boolean {
  let start=0, previousBottom: number | undefined;
  while(start<rects.length) {
    const [,endRow]=row(start,rects.length,layout);
    let bottom=-Infinity, top: number | undefined, previousX: [number,number] | undefined;
    for(const [left,y,width,height] of rects.slice(start,endRow)) {
      const right=left+width,end=y+height;
      if(![left,y,width,height,right,end].every(Number.isFinite) || width<=0 || height<=0 || right<=left || end<=y || (top!==undefined && top!==y) || (previousBottom!==undefined && y<=previousBottom) || (previousX!==undefined && left<=previousX[1] && right>=previousX[0])) return false;
      top=y; bottom=Math.max(bottom,end); previousX=[left,right];
    }
    previousBottom=bottom; start=endRow;
  }
  return true;
}
function candidate(rects: Rect[], layout: Layout, x: number, y: number) {
  let comparisons=0;
  if(!ordered(rects,layout) || !Number.isFinite(x) || !Number.isFinite(y)) return { hit: rects.findIndex(r=>contains(r,x,y)), fallback:true, comparisons };
  let lo=0,hi=rects.length;
  while(lo<hi){comparisons++;const mid=Math.floor((lo+hi)/2);if(rects[mid][1]<=y)lo=mid+1;else hi=mid;}
  if(lo===0)return {hit:-1,fallback:false,comparisons};
  const [start,end]=row(lo-1,rects.length,layout);
  for(let i=start;i<end;i++){comparisons++;if(contains(rects[i],x,y))return {hit:i,fallback:false,comparisons};}
  return {hit:-1,fallback:false,comparisons};
}
test("candidate page hit agrees with SQLite ordered AABB oracle",()=>{
  const db=new Database(":memory:");
  db.exec("CREATE TABLE rects (i INTEGER, l REAL, t REAL, w REAL, h REAL)");
  const insert=db.query("INSERT INTO rects VALUES (?, ?, ?, ?, ?)");
  const oracle=db.query("SELECT i FROM rects WHERE w > 0 AND h > 0 AND ?1 >= l AND ?1 <= l+w AND ?2 >= t AND ?2 <= t+h ORDER BY i LIMIT 1");
  let checks=0;
  const cases=[...fixture.cases, {name:"same row overlap",rects:[[0,0,10,10],[5,0,10,10]],points:[[7,5]]}, {name:"vertical overlap",rects:[[0,0,10,10],[0,9,10,10]],points:[[5,9]]}, {name:"rounding degenerate",rects:[[1e20,0,1,1]],points:[[1e20,0]]}];
  for(const c of cases) {
    const layout={spread:c.name==="cover odd"||c.name==="mixed rotated"||c.name==="same row overlap",cover:c.name==="cover odd"};
    const rects=c.rects as Rect[];
    db.exec("DELETE FROM rects");
    rects.forEach((r,i)=>insert.run(i,...r));
    for(const raw of c.points) {
      const [x,y]=raw.map(v=>v==="NaN"?NaN:Number(v));
      const result=candidate(rects,layout,x,y);
      const expected=Number.isFinite(x)&&Number.isFinite(y) ? (oracle.get(x,y) as {i:number}|null)?.i??-1 : rects.findIndex(r=>contains(r,x,y));
      expect(result.hit,c.name).toBe(expected);
      if(["zero","rounded gap","same row overlap","vertical overlap","rounding degenerate"].includes(c.name))expect(result.fallback,c.name).toBe(true);
      checks++;
    }
  }
  expect(checks).toBeGreaterThan(15);
  const large: Rect[]=Array.from({length:65536},(_,i)=>[0,i*116,100,100]);
  const result=candidate(large,{spread:false,cover:false},50,65535*116+50);
  expect(result.hit).toBe(65535);expect(result.comparisons).toBeLessThanOrEqual(18);
  db.close();
});
