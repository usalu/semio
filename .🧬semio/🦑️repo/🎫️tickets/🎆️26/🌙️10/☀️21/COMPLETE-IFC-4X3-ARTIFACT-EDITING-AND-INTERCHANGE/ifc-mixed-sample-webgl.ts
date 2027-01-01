/** 🖥️ Tests shared triangle sample coverage through WebGL2 on a dedicated browser canvas. */
import type {MixedSampleScene} from "./ifc-mixed-sample-raster.ts";

const geometryVertex=`#version 300 es
layout(location=0) in vec2 point;
layout(location=1) in vec2 uv;
uniform vec2 viewportSize;
out highp vec2 sampleUV;
void main(){
 vec2 position=point/viewportSize;
 gl_Position=vec4(2.0*position.x-1.0,1.0-2.0*position.y,0.0,1.0);
 sampleUV=uv;
}`;
const geometryFragment=`#version 300 es
precision highp float;
precision highp int;
uniform sampler2D image;
uniform ivec2 imageSize;
uniform int axis;
in highp vec2 sampleUV;
out vec4 color;
int repeatIndex(int i,int n){return i-n*int(floor(float(i)/float(n)));}
void main(){
 ivec2 i=ivec2(floor(sampleUV));
 i=axis==0?ivec2(repeatIndex(i.x,imageSize.x),clamp(i.y,0,imageSize.y-1))
          :ivec2(clamp(i.x,0,imageSize.x-1),repeatIndex(i.y,imageSize.y));
 vec4 pixel=texelFetch(image,i,0);
 color=vec4(pixel.rgb*pixel.a,pixel.a);
}`;
const resolveVertex=`#version 300 es
void main(){
 vec2 point=vec2(float((gl_VertexID<<1)&2),float(gl_VertexID&2));
 gl_Position=vec4(point*2.0-1.0,0.0,1.0);
}`;
const resolveFragment=`#version 300 es
precision highp float;
uniform sampler2D samples;
out vec4 color;
void main(){
 ivec2 origin=2*ivec2(gl_FragCoord.xy);
 vec4 value=0.25*(texelFetch(samples,origin,0)+texelFetch(samples,origin+ivec2(1,0),0)+
                  texelFetch(samples,origin+ivec2(0,1),0)+texelFetch(samples,origin+ivec2(1,1),0));
 color=vec4(value.a>0.0?value.rgb/value.a:vec3(0.0),value.a);
}`;

function required<T>(value:T|null,what:string):T{
 if(value===null)throw new Error("Missing WebGL2 "+what);
 return value;
}

/** 🎨 Resolves four real GPU samples per output pixel before exporting diagnostic bytes. */
export function renderMixedSamplesWebGL(canvas:HTMLCanvasElement,scene:MixedSampleScene):Uint8ClampedArray{
 const {width,height,image,layers}=scene,size=(n:number)=>Number.isInteger(n)&&n>=1&&n<=64;
 if(![width,height,image.width,image.height].every(size)||image.rgba.length!==4*image.width*image.height||
    !image.rgba.every(n=>Number.isInteger(n)&&n>=0&&n<=255)||!layers.length||layers.length>64||
    !layers.every(({axis,vertices})=>(axis==="s"||axis==="t")&&vertices.length===3&&
     vertices.every(v=>v.length===4&&v.every(n=>Number.isFinite(n)&&Math.abs(n)<=8192))))throw new RangeError("Mixed texture raster bounds");
 const gl=required(canvas.getContext("webgl2",{antialias:false,premultipliedAlpha:false}),"context"),dispose:(()=>void)[]=[];
 const shader=(type:number,source:string)=>{
  const result=required(gl.createShader(type),"shader");dispose.push(()=>gl.deleteShader(result));
  gl.shaderSource(result,source);gl.compileShader(result);
  if(!gl.getShaderParameter(result,gl.COMPILE_STATUS))throw new Error(String(gl.getShaderInfoLog(result)));
  return result;
 };
 const program=(vertex:string,fragment:string)=>{
  const result=required(gl.createProgram(),"program");dispose.push(()=>gl.deleteProgram(result));
  gl.attachShader(result,shader(gl.VERTEX_SHADER,vertex));gl.attachShader(result,shader(gl.FRAGMENT_SHADER,fragment));gl.linkProgram(result);
  if(!gl.getProgramParameter(result,gl.LINK_STATUS))throw new Error(String(gl.getProgramInfoLog(result)));
  return result;
 };
 const texture=(w:number,h:number,bytes:Uint8Array|null)=>{
  const result=required(gl.createTexture(),"texture");dispose.push(()=>gl.deleteTexture(result));
  gl.bindTexture(gl.TEXTURE_2D,result);
  gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);
  gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA8,w,h,0,gl.RGBA,gl.UNSIGNED_BYTE,bytes);
  return result;
 };
 const target=(texture:WebGLTexture)=>{
  gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,texture,0);
  if(gl.checkFramebufferStatus(gl.FRAMEBUFFER)!==gl.FRAMEBUFFER_COMPLETE)throw new Error("Incomplete mixed texture framebuffer");
 };
 try{
  const painting=program(geometryVertex,geometryFragment),resolving=program(resolveVertex,resolveFragment);
  const input=texture(image.width,image.height,Uint8Array.from(image.rgba)),samples=texture(width*2,height*2,null),resolved=texture(width,height,null);
  const frame=required(gl.createFramebuffer(),"framebuffer");dispose.push(()=>gl.deleteFramebuffer(frame));
  const vao=required(gl.createVertexArray(),"vertex array");dispose.push(()=>gl.deleteVertexArray(vao));
  const data=required(gl.createBuffer(),"vertex buffer");dispose.push(()=>gl.deleteBuffer(data));
  const vertices=new Float32Array(layers.flatMap(face=>face.vertices.flatMap(([x,y,u,v])=>[Math.round(x*256)/256,Math.round(y*256)/256,u,v])));
  gl.bindVertexArray(vao);gl.bindBuffer(gl.ARRAY_BUFFER,data);gl.bufferData(gl.ARRAY_BUFFER,vertices,gl.STREAM_DRAW);
  gl.enableVertexAttribArray(0);gl.enableVertexAttribArray(1);
  gl.vertexAttribPointer(0,2,gl.FLOAT,false,16,0);gl.vertexAttribPointer(1,2,gl.FLOAT,false,16,8);
  gl.bindFramebuffer(gl.FRAMEBUFFER,frame);target(samples);gl.viewport(0,0,width*2,height*2);
  gl.disable(gl.DITHER);gl.clearColor(0,0,0,0);gl.clear(gl.COLOR_BUFFER_BIT);
  gl.enable(gl.BLEND);gl.blendFunc(gl.ONE,gl.ONE_MINUS_SRC_ALPHA);
  gl.useProgram(painting);gl.activeTexture(gl.TEXTURE0);gl.bindTexture(gl.TEXTURE_2D,input);
  gl.uniform1i(gl.getUniformLocation(painting,"image"),0);
  gl.uniform2i(gl.getUniformLocation(painting,"imageSize"),image.width,image.height);
  gl.uniform2f(gl.getUniformLocation(painting,"viewportSize"),width,height);
  const repeatAxis=gl.getUniformLocation(painting,"axis");
  for(const [index,face] of layers.entries()){
   gl.uniform1i(repeatAxis,face.axis==="s"?0:1);
   gl.drawArrays(gl.TRIANGLES,3*index,3);
  }
  target(resolved);gl.viewport(0,0,width,height);gl.disable(gl.BLEND);
  gl.useProgram(resolving);gl.bindTexture(gl.TEXTURE_2D,samples);gl.uniform1i(gl.getUniformLocation(resolving,"samples"),0);
  gl.drawArrays(gl.TRIANGLES,0,3);
  const readback=new Uint8Array(4*width*height),result=new Uint8ClampedArray(readback.length);
  gl.readPixels(0,0,width,height,gl.RGBA,gl.UNSIGNED_BYTE,readback);
  if(gl.getError()!==gl.NO_ERROR||gl.isContextLost())throw new Error("Mixed texture WebGL2 readback failed");
  for(let row=0;row<height;row++)result.set(readback.subarray(4*row*width,4*(row+1)*width),4*(height-row-1)*width);
  return result;
 }finally{
  gl.bindFramebuffer(gl.FRAMEBUFFER,null);gl.bindVertexArray(null);gl.useProgram(null);
  for(const release of dispose.reverse())release();
 }
}
