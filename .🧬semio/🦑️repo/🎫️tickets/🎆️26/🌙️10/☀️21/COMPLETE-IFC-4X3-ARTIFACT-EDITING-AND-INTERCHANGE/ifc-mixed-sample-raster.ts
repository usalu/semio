/** 🖼️ Reference multisample compositor for IFC mixed-repeat texture frames. */
type Axis="s"|"t";
type Vertex=readonly [number,number,number,number];
type Face=Readonly<{axis:Axis;vertices:readonly [Vertex,Vertex,Vertex]}>;
export type MixedSampleScene=Readonly<{width:number;height:number;image:Readonly<{width:number;height:number;rgba:readonly number[]}>;layers:readonly Face[]}>;

const scale=256,quarter=scale/4;
const offsets=[quarter,3*quarter];
const size=(n:number)=>Number.isInteger(n)&&n>=1&&n<=64;
const edge=(a:Vertex,b:Vertex,x:number,y:number)=>(b[0]-a[0])*(y-a[1])-(b[1]-a[1])*(x-a[0]);
const inclusive=(a:Vertex,b:Vertex)=>b[1]<a[1]||b[1]===a[1]&&b[0]>a[0];
const hit=(area:number,owns:boolean)=>area>0||area===0&&owns;
const repeat=(n:number,limit:number)=>((n%limit)+limit)%limit;
const clamp=(n:number,limit:number)=>Math.max(0,Math.min(limit-1,n));

/** 📐 Snaps screen edges to a shared fixed grid before interpolation and source-over. */
export function* rasterizeMixedSamples(scene:MixedSampleScene,signal?:AbortSignal):Generator<number,Uint8ClampedArray>{
 signal?.throwIfAborted();
 const {width,height,image,layers}=scene,{width:imageWidth,height:imageHeight}=image;
 if(!size(width)||!size(height)||!size(imageWidth)||!size(imageHeight)||
    image.rgba.length!==4*imageWidth*imageHeight||!image.rgba.every(byte=>Number.isInteger(byte)&&byte>=0&&byte<=255)||
    !layers.length||layers.length>64)throw new RangeError("Mixed texture raster bounds");
 const rgba=[...image.rgba],faces=layers.map(({axis,vertices})=>{
  if((axis!=="s"&&axis!=="t")||vertices.length!==3||
     !vertices.every(vertex=>vertex.length===4&&vertex.every(n=>Number.isFinite(n)&&Math.abs(n)<=8192)))
   throw new RangeError("Finite bounded texture triangles required");
  const [a,b,c]=vertices.map(([x,y,u,v])=>[Math.round(x*scale),Math.round(y*scale),u,v] as const) as [Vertex,Vertex,Vertex];
  const area=edge(a,b,c[0],c[1]);
  if(!area)throw new RangeError("Texture triangle needs distinct screen area");
  return {axis,vertices:area>0?[a,b,c] as const:[a,c,b] as const,area:Math.abs(area)};
 });
 const samples=new Float64Array(width*height*16);
 for(const [index,{axis,vertices:[a,b,c],area}] of faces.entries()){
  const minX=Math.max(0,Math.floor(Math.min(a[0],b[0],c[0])/scale)),maxX=Math.min(width,Math.ceil(Math.max(a[0],b[0],c[0])/scale));
  const minY=Math.max(0,Math.floor(Math.min(a[1],b[1],c[1])/scale)),maxY=Math.min(height,Math.ceil(Math.max(a[1],b[1],c[1])/scale));
  const ownsA=inclusive(b,c),ownsB=inclusive(c,a),ownsC=inclusive(a,b);
  for(let y=minY;y<maxY;y++){
   signal?.throwIfAborted();
   for(let x=minX;x<maxX;x++)for(const [row,dy] of offsets.entries())for(const [column,dx] of offsets.entries()){
    const px=x*scale+dx,py=y*scale+dy,wa=edge(b,c,px,py),wb=edge(c,a,px,py),wc=edge(a,b,px,py);
    if(!hit(wa,ownsA)||!hit(wb,ownsB)||!hit(wc,ownsC))continue;
    const u=Math.floor((wa*a[2]+wb*b[2]+wc*c[2])/area),v=Math.floor((wa*a[3]+wb*b[3]+wc*c[3])/area);
    const sx=axis==="s"?repeat(u,imageWidth):clamp(u,imageWidth);
    const sy=axis==="t"?repeat(v,imageHeight):clamp(v,imageHeight);
    const source=(sy*imageWidth+sx)*4,dest=(y*width+x)*16+(2*row+column)*4;
    const alpha=rgba[source+3]!/255,residual=1-alpha;
    for(let k=0;k<3;k++)samples[dest+k]=rgba[source+k]!*alpha+samples[dest+k]!*residual;
    samples[dest+3]=alpha+samples[dest+3]!*residual;
   }
   yield (index+(y-minY+1)/(maxY-minY))/faces.length;
  }
 }
 signal?.throwIfAborted();
 const output=new Uint8ClampedArray(width*height*4);
 for(let i=0;i<output.length;i+=4){
  const at=i*4,alpha=samples[at+3]!+samples[at+7]!+samples[at+11]!+samples[at+15]!;
  if(alpha>0)for(let k=0;k<3;k++)output[i+k]=(samples[at+k]!+samples[at+k+4]!+samples[at+k+8]!+samples[at+k+12]!)/alpha;
  output[i+3]=alpha*255/4;
 }
 return output;
}
