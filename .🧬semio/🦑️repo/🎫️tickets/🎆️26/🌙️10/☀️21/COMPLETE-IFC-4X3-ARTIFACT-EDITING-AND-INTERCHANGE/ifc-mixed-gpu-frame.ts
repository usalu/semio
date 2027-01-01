/** 🖥️ Draws the native ordered face plan into one shared multisample GPU surface. */
import {createGpuTextureResidency} from "./ifc-gpu-texture-residency.ts";
import type {GpuFacePass,ScreenTriangle} from "./ifc-mixed-gpu-face-plan.ts";

const geometryVertex=`#version 300 es
layout(location=0) in vec2 point;
layout(location=1) in vec2 uv;
uniform vec2 viewportSize;
out highp vec2 sampleUV;
void main(){
 vec2 p=point/viewportSize;
 gl_Position=vec4(2.0*p.x-1.0,1.0-2.0*p.y,0.0,1.0);
 sampleUV=uv;
}`;
const geometryFragment=`#version 300 es
precision highp float;
precision highp int;
uniform sampler2D image;
uniform ivec2 extent;
uniform vec4 fill;
uniform int addressing;
in highp vec2 sampleUV;
out vec4 color;
int period(int i,int n){return i-n*int(floor(float(i)/float(n)));}
void main(){
 vec4 pixel=fill;
 if(addressing!=0){
  ivec2 i=ivec2(floor(sampleUV));
  i.x=addressing==2||addressing==3?period(i.x,extent.x):clamp(i.x,0,extent.x-1);
  i.y=addressing==2||addressing==4?period(i.y,extent.y):clamp(i.y,0,extent.y-1);
  pixel=texelFetch(image,i,0);
  pixel.a*=fill.a;
 }
 color=vec4(pixel.rgb*pixel.a,pixel.a);
}`;
const resolveVertex=`#version 300 es
void main(){
 vec2 p=vec2(float((gl_VertexID<<1)&2),float(gl_VertexID&2));
 gl_Position=vec4(p*2.0-1.0,0.0,1.0);
}`;
const resolveFragment=`#version 300 es
precision highp float;
uniform sampler2D coverage;
out vec4 color;
void main(){
 ivec2 p=2*ivec2(gl_FragCoord.xy);
 color=0.25*(texelFetch(coverage,p,0)+texelFetch(coverage,p+ivec2(1,0),0)+
             texelFetch(coverage,p+ivec2(0,1),0)+texelFetch(coverage,p+ivec2(1,1),0));
}`;

type Image=HTMLCanvasElement;
type Command=GpuFacePass<Image>["commands"][number];
type Style={mode:number;alpha:number;red:number;green:number;blue:number;image?:Image};
type Draw=Style&{first:number;count:number};
const mode={clamp:1,repeat:2,"repeat-s":3,"repeat-t":4} as const;
const zeros:ScreenTriangle=[[0,0],[0,0],[0,0]];
const maxSamples=8_388_608,maxUpload=16*1024*1024,maxVertices=1_048_576;
const same=(a:Style,b:Style)=>a.mode===b.mode&&a.alpha===b.alpha&&a.red===b.red&&a.green===b.green&&a.blue===b.blue&&a.image===b.image;

function style(command:Command):Style{
 if(command.kind==="texture")return {mode:mode[command.address],alpha:command.opacity,red:0,green:0,blue:0,image:command.image};
 const [r,g,b,a]=command.rgba;
 return {mode:0,alpha:a/255,red:r/255,green:g/255,blue:b/255};
}

function required<T>(value:T|null,what:string):T{
 if(value===null)throw new Error("Missing WebGL2 "+what);
 return value;
}

function assemble(gl:WebGL2RenderingContext,vertex:string,fragment:string):WebGLProgram{
 const program=required(gl.createProgram(),"program"),shaders:WebGLShader[]=[];
 try{
  for(const [kind,text] of [[gl.VERTEX_SHADER,vertex],[gl.FRAGMENT_SHADER,fragment]] as const){
   const shader=required(gl.createShader(kind),"shader");shaders.push(shader);
   gl.shaderSource(shader,text);gl.compileShader(shader);
   if(!gl.getShaderParameter(shader,gl.COMPILE_STATUS))throw new Error(String(gl.getShaderInfoLog(shader)));
   gl.attachShader(program,shader);
  }
  gl.linkProgram(program);
  if(!gl.getProgramParameter(program,gl.LINK_STATUS))throw new Error(String(gl.getProgramInfoLog(program)));
  return program;
 }catch(error){gl.deleteProgram(program);throw error;}
 finally{for(const shader of shaders)gl.deleteShader(shader);}
}

/** 🎨 Resolves straight to a browser canvas, with no frame-sized CPU readback. */
export function createGpuFaceRenderer(canvas:HTMLCanvasElement){
 let gl:WebGL2RenderingContext|null;
 try{gl=canvas.getContext("webgl2",{alpha:true,antialias:false,premultipliedAlpha:true,preserveDrawingBuffer:false});}
 catch{return;}
 if(!gl)return;
 const destroy:(()=>void)[]=[];
 try{
  const painting=assemble(gl,geometryVertex,geometryFragment);destroy.push(()=>gl.deleteProgram(painting));
  const resolvePass=assemble(gl,resolveVertex,resolveFragment);destroy.push(()=>gl.deleteProgram(resolvePass));
  const vao=required(gl.createVertexArray(),"vertex array");destroy.push(()=>gl.deleteVertexArray(vao));
  const buffer=required(gl.createBuffer(),"vertex buffer");destroy.push(()=>gl.deleteBuffer(buffer));
  const frame=required(gl.createFramebuffer(),"framebuffer");destroy.push(()=>gl.deleteFramebuffer(frame));
  const coverage=required(gl.createTexture(),"sample texture");destroy.push(()=>gl.deleteTexture(coverage));
  const flat=required(gl.createTexture(),"flat texture");destroy.push(()=>gl.deleteTexture(flat));
  gl.bindTexture(gl.TEXTURE_2D,flat);
  gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);
  gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,1,1,0,gl.RGBA,gl.UNSIGNED_BYTE,new Uint8Array([255,255,255,255]));
  const uniforms={
   viewportSize:gl.getUniformLocation(painting,"viewportSize"),
   image:gl.getUniformLocation(painting,"image"),extent:gl.getUniformLocation(painting,"extent"),
   fill:gl.getUniformLocation(painting,"fill"),addressing:gl.getUniformLocation(painting,"addressing"),
   coverage:gl.getUniformLocation(resolvePass,"coverage"),
  };
  const largest=Number(gl.getParameter(gl.MAX_TEXTURE_SIZE));
  const residency=createGpuTextureResidency<Image,WebGLTexture>(maxUpload,item=>gl.deleteTexture(item));
  destroy.push(residency.dispose);
  const upload=(image:Image):WebGLTexture=>{
   const item=required(gl.createTexture(),"viewport texture");
   try{
    gl.bindTexture(gl.TEXTURE_2D,item);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL,false);
    gl.pixelStorei(gl.UNPACK_COLORSPACE_CONVERSION_WEBGL,gl.NONE);
    gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,gl.RGBA,gl.UNSIGNED_BYTE,image);
    if(gl.getError()!==gl.NO_ERROR)throw new Error("Viewport texture upload failed");
    return item;
   }catch(error){gl.deleteTexture(item);throw error;}
  };
  let generation=0,disposed=false,sampleWidth=0,sampleHeight=0;
  const dispose=()=>{if(disposed)return;disposed=true;generation++;for(const release of destroy.reverse())release();};
  function* paint(plan:GpuFacePass<Image>,width:number,height:number,signal?:AbortSignal):Generator<number,boolean>{
   const stamp=++generation,current=()=>!disposed&&stamp===generation&&!signal?.aborted&&!gl!.isContextLost();
   if(!current()||!Number.isInteger(width)||!Number.isInteger(height)||width<1||height<1||
      2*Math.max(width,height)>largest||4*width*height>maxSamples)return false;
   const roster=new Map<Image,WebGLTexture>();
   const count=3*plan.commands.reduce((n,command)=>n+(command.kind==="texture"?1:command.triangles.length),0);
   if(count>maxVertices)return false;
   const vertices=new Float32Array(count*4),draws:Draw[]=[];
   const images=residency.begin();
   let at=0;
   try{
    for(const [index,command] of plan.commands.entries()){
     const data=style(command),before=at/4;
     const geometry=command.kind==="texture"?[command.points]:command.triangles;
     const uvs=command.kind==="texture"?command.uv:zeros;
     for(const triangle of geometry)for(let i=0;i<3;i++){
      const [x,y]=triangle[i]!,[u,v]=uvs[i]!;
      vertices[at++]=x;vertices[at++]=y;vertices[at++]=u;vertices[at++]=v;
     }
     const size=at/4-before,previous=draws.at(-1);
     if(previous&&same(previous,data))previous.count+=size;
     else draws.push({...data,first:before,count:size});
     if(data.image&&!roster.has(data.image)){
      const item=images.acquire(data.image,upload);
      if(!item)return false;
      roster.set(data.image,item);
     }
     if((index+1)%256===0){yield .4*(index+1)/plan.commands.length;if(!current())return false;}
    }
    const context=gl!;
    if(canvas.width!==width)canvas.width=width;
    if(canvas.height!==height)canvas.height=height;
    context.bindFramebuffer(context.FRAMEBUFFER,frame);context.bindTexture(context.TEXTURE_2D,coverage);
    if(sampleWidth!==width||sampleHeight!==height){
     context.texParameteri(context.TEXTURE_2D,context.TEXTURE_MIN_FILTER,context.NEAREST);
     context.texParameteri(context.TEXTURE_2D,context.TEXTURE_MAG_FILTER,context.NEAREST);
     context.texImage2D(context.TEXTURE_2D,0,context.RGBA8,width*2,height*2,0,context.RGBA,context.UNSIGNED_BYTE,null);
     context.framebufferTexture2D(context.FRAMEBUFFER,context.COLOR_ATTACHMENT0,context.TEXTURE_2D,coverage,0);
     if(context.checkFramebufferStatus(context.FRAMEBUFFER)!==context.FRAMEBUFFER_COMPLETE)return false;
     sampleWidth=width;sampleHeight=height;
    }
    context.bindVertexArray(vao);context.bindBuffer(context.ARRAY_BUFFER,buffer);context.bufferData(context.ARRAY_BUFFER,vertices,context.STREAM_DRAW);
    context.enableVertexAttribArray(0);context.enableVertexAttribArray(1);
    context.vertexAttribPointer(0,2,context.FLOAT,false,16,0);context.vertexAttribPointer(1,2,context.FLOAT,false,16,8);
    context.viewport(0,0,width*2,height*2);context.clearColor(0,0,0,0);context.clear(context.COLOR_BUFFER_BIT);
    context.disable(context.DITHER);context.enable(context.BLEND);context.blendFunc(context.ONE,context.ONE_MINUS_SRC_ALPHA);
    context.useProgram(painting);context.activeTexture(context.TEXTURE0);context.uniform1i(uniforms.image,0);
    context.uniform2f(uniforms.viewportSize,width,height);
    for(const [index,draw] of draws.entries()){
     if(!current())return false;
     context.uniform4f(uniforms.fill,draw.red,draw.green,draw.blue,draw.alpha);
     context.uniform1i(uniforms.addressing,draw.mode);
     if(draw.image){
      context.bindTexture(context.TEXTURE_2D,roster.get(draw.image)!);
      context.uniform2i(uniforms.extent,draw.image.width,draw.image.height);
     }else context.bindTexture(context.TEXTURE_2D,flat);
     context.drawArrays(context.TRIANGLES,draw.first,draw.count);
     if((index+1)%128===0){yield .4+.6*(index+1)/draws.length;if(!current())return false;}
    }
    if(!current()||context.getError()!==context.NO_ERROR)return false;
    context.bindFramebuffer(context.FRAMEBUFFER,null);context.viewport(0,0,width,height);
    context.disable(context.BLEND);context.useProgram(resolvePass);context.bindTexture(context.TEXTURE_2D,coverage);
    context.uniform1i(uniforms.coverage,0);context.drawArrays(context.TRIANGLES,0,3);
    return current()&&context.getError()===context.NO_ERROR;
   }catch{return false;}
   finally{images.close();}
  }
  return {paint,dispose};
 }catch{for(const release of destroy.reverse())release();return;}
}
