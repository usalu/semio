import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";
import {orient2d} from "robust-predicates";
import {ShapeUtils,Triangle,Vector2,Vector3} from "three";
const cases=JSON.parse(readFileSync(`${import.meta.dir}/concave-validity.fixture.json`,"utf8")).cases;
type Point=[number,number,number];
class Reference {
  private phase:"sum"|"plane"|"pairs"="sum";private cursor=0;private i=0;private j=1;private normal=[0,0,0];private axis=0;private norm=0;private area=0;private terminal="";public completed=0;
  constructor(private readonly p:readonly Point[],private readonly tolerance:number) {if(!Number.isFinite(tolerance)||tolerance<0)this.terminal="tolerance";else if(p.length<3)this.terminal="few"}
  cancel(){if(!this.terminal)this.terminal="cancelled";return this.terminal}
  step(){if(this.terminal)return this.terminal;this.completed++;const n=this.p.length,o=this.p[0];
    if(this.phase==="sum"){const a=this.p[this.cursor],b=this.p[(this.cursor+1)%n];if(![...a,...b].every(Number.isFinite))return this.terminal="nonfinite";if(a.every((v,k)=>v===b[k]))return this.terminal="degenerate";const x=a.map((v,k)=>v-o[k]),y=b.map((v,k)=>v-o[k]);this.normal[0]+=x[1]*y[2]-x[2]*y[1];this.normal[1]+=x[2]*y[0]-x[0]*y[2];this.normal[2]+=x[0]*y[1]-x[1]*y[0];if(!this.normal.every(Number.isFinite))return this.terminal="nonfinite";if(++this.cursor===n){this.norm=Math.hypot(...this.normal);if(!Number.isFinite(this.norm))return this.terminal="nonfinite";if(!this.norm)return this.terminal="degenerate";this.area=this.norm/2;this.axis=this.normal.map(Math.abs).indexOf(Math.max(...this.normal.map(Math.abs)));this.cursor=0;this.phase="plane"}}
    else if(this.phase==="plane"){const x=this.p[this.cursor].map((v,k)=>v-o[k]);const d=Math.abs(x.reduce((s,v,k)=>s+v*this.normal[k]/this.norm,0));if(!Number.isFinite(d))return this.terminal="nonfinite";if(d>this.tolerance)return this.terminal="nonplanar";if(++this.cursor===n)this.phase="pairs"}
    else{const [i,j]=[this.i,this.j], axes=[0,1,2].filter(k=>k!==this.axis),project=(k:number)=>axes.map(a=>this.p[k][a]-o[a]),a=project(i),b=project((i+1)%n),c=project(j),d=project((j+1)%n);const side=(x:number[],y:number[],z:number[])=>orient2d(x[0],x[1],y[0],y[1],z[0],z[1]);const adjacent=j===i+1||(i===0&&j===n-1);
      if(adjacent){const [x,y,z]=j===i+1?[a,b,d]:[c,d,b];if(side(x,y,z)===0&&(x[0]-y[0])*(z[0]-y[0])+(x[1]-y[1])*(z[1]-y[1])>=0)return this.terminal="ambiguous"}
      else if(Math.min(a[0],b[0])<=Math.max(c[0],d[0])&&Math.min(c[0],d[0])<=Math.max(a[0],b[0])&&Math.min(a[1],b[1])<=Math.max(c[1],d[1])&&Math.min(c[1],d[1])<=Math.max(a[1],b[1])){const s=[side(a,b,c),side(a,b,d),side(c,d,a),side(c,d,b)];if(s.some(x=>x===0))return this.terminal="ambiguous";if(Math.sign(s[0])!==Math.sign(s[1])&&Math.sign(s[2])!==Math.sign(s[3]))return this.terminal="crossing"}
      if(++this.j===n){this.i++;this.j=this.i+1}if(this.i+1===n)return this.terminal="valid"}
    return "pending";
  }
  get resultArea(){return this.area}
}
function finish(points:readonly Point[],expected:string,area?:number){const w=new Reference(points,1e-8);let previous=0,result="pending";while(result==="pending"){result=w.step();assert.equal(w.completed,previous+1);previous=w.completed;assert.ok(previous<=2*points.length+points.length*(points.length-1)/2)}assert.equal(result,expected);if(area!==undefined)assert.ok(Math.abs(w.resultArea-area)<1e-10);return previous}
const ring=cases[0].vertices as Point[];const triangulated=ShapeUtils.triangulateShape(ring.map(p=>new Vector2(p[0],p[1])),[]).reduce((sum,[a,b,c])=>sum+new Triangle(...[a,b,c].map(i=>new Vector3(...ring[i])) as [Vector3,Vector3,Vector3]).getArea(),0);assert.equal(triangulated,10);
for(let k=0;k<ring.length;k++){const a=[...ring.slice(k),...ring.slice(0,k)];finish(a,"valid",10);finish([...a].reverse(),"valid",10);finish(a.map(p=>[1e9+p[0],-2e9,3e9+p[1]]),"valid",10)}
finish(cases[1].vertices,"crossing");finish(cases[2].vertices,"nonplanar");finish([[0,0,0],[1,0,0],[1,0,0],[0,1,0]],"degenerate");
finish([[0,0,0],[2,0,0],[4,0,0],[4,4,0],[0,4,0]],"valid",16);
const total=finish(ring,"valid",10);for(let n=0;n<total;n++){const w=new Reference(ring,1e-8);for(let i=0;i<n;i++)assert.equal(w.step(),"pending");assert.equal(w.cancel(),"cancelled");const before=w.completed;assert.equal(w.step(),"cancelled");assert.equal(w.completed,before)}
console.log(`valid/reversed/rotated, malformed and ${total} cancellation prefixes PASS; independent Three and robust-predicates`);
