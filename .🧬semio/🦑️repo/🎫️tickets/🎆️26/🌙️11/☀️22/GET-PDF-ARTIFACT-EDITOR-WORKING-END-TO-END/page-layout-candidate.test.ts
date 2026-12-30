import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
const corpus=JSON.parse(readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/🧪️page-spread.json","utf8"));
type L={spread:boolean;cover:boolean};
const row=(p:number,n:number,l:L):[number,number]=>{if(!l.spread)return[p,Math.min(p+1,n)];if(l.cover&&p===0)return[0,Math.min(1,n)];const first=p-(p-Number(l.cover))%2;return[first,Math.min(first+2,n)]};
const maximum=(a:number,b:number)=>Number.isNaN(a)?b:Number.isNaN(b)?a:Math.max(a,b);
function legacy(sizes:number[][],l:L){const rows:[number,number][]=[];for(let i=0;i<sizes.length;){const r=row(i,sizes.length,l);rows.push(r);i=r[1]}const cover=(r:[number,number])=>l.spread&&l.cover&&r[0]===0;const spine=l.spread?rows.filter(r=>!cover(r)).reduce((v,r)=>maximum(v,sizes[r[0]][0]),0):0;const right=spine>0?spine+16:0;let top=0;const out:number[][]=[];for(const r of rows){for(let i=r[0];i<r[1];i++){const [w,h]=sizes[i];out[i]=[!l.spread?0:cover(r)||i>r[0]?right:spine-w,top,w,h]}let height=0;for(let i=r[0];i<r[1];i++)height=maximum(height,sizes[i][1]);top+=height+16}return out}
function walker(sizes:number[][],l:L){const n=sizes.length;const cover=(r:[number,number])=>l.spread&&l.cover&&r[0]===0;let spine=0;for(let i=0;i<n;){const r=row(i,n,l);if(l.spread&&!cover(r))spine=maximum(spine,sizes[r[0]][0]);i=r[1]}const right=spine>0?spine+16:0;let top=0;const out:number[][]=[];for(let i=0;i<n;){const r=row(i,n,l);for(let p=r[0];p<r[1];p++){const [w,h]=sizes[p];out.push([!l.spread?0:cover(r)||p>r[0]?right:spine-w,top,w,h])}let h=0;for(let p=r[0];p<r[1];p++)h=maximum(h,sizes[p][1]);top+=h+16;i=r[1]}return out}
const bits=(x:number)=>{const a=new ArrayBuffer(8),v=new DataView(a);v.setFloat64(0,x);return v.getBigUint64(0)};
const sameBits=(a:number[][],b:number[][])=>{expect(a.length).toBe(b.length);for(let i=0;i<a.length;i++)for(let j=0;j<4;j++)expect(bits(a[i][j])).toBe(bits(b[i][j]))};
test("shared placement traversal preserves corpus and IEEE-bit model",()=>{
 const db=new Database(":memory:");db.exec("CREATE TABLE pages (i INTEGER, rowidn INTEGER, width REAL, height REAL)");
 const ins=db.query("INSERT INTO pages VALUES(?,?,?,?)");
 for(const c of corpus.layouts){const l={spread:c.spread,cover:c.cover};const sizes=c.pages.map((p:{size:number[],rotate?:number})=>p.rotate===90||p.rotate===270?[p.size[1],p.size[0]]:p.size);const got=walker(sizes,l);sameBits(got,legacy(sizes,l));expect(got).toEqual(c.rects);db.exec("DELETE FROM pages");sizes.forEach((v:number[],i:number)=>ins.run(i,row(i,sizes.length,l)[0],v[0],v[1]));const totals=db.query("SELECT rowidn, max(height) AS h FROM pages GROUP BY rowidn ORDER BY rowidn").all() as {rowidn:number,h:number}[];let y=0;for(const r of totals){expect(got[r.rowidn][1]).toBe(y);y+=Math.max(0,r.h)+16}}
 const oddities=[[],[[-0,0],[0,-0]],[[1,Infinity],[5,NaN],[1e308,1e308]],[[Number.MIN_VALUE,Number.MIN_VALUE],[Infinity,0]],[[1e20,1e20],[1,1]]];
 for(const sizes of oddities)for(const l of [{spread:false,cover:false},{spread:true,cover:false},{spread:true,cover:true}])sameBits(walker(sizes,l),legacy(sizes,l));
 db.close();
});

test("cropped and rotated dimensions agree with independent SQL arithmetic",()=>{
 const db=new Database(":memory:");
 const q=db.query("SELECT (min(?3,?7)-max(?1,?5))*?9 AS w, (min(?4,?8)-max(?2,?6))*?9 AS h");
 const cases=[{media:[0,0,200,300],crop:[20,30,180,270],unit:2,rotate:90,expected:[480,320]},{media:[0,0,400,200],crop:[0,0,300,150],unit:0.5,rotate:0,expected:[150,75]}];
 const sizes=cases.map(c=>{const r=q.get(...c.media,...c.crop,c.unit) as {w:number,h:number};return c.rotate===90?[r.h,r.w]:[r.w,r.h]});
 expect(sizes).toEqual(cases.map(c=>c.expected));
 const layout={spread:true,cover:false};sameBits(walker(sizes,layout),legacy(sizes,layout));
 expect(walker(sizes,layout)).toEqual([[0,0,480,320],[496,0,150,75]]);
 db.close();
});
