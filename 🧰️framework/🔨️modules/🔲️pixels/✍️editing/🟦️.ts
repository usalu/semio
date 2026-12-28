/** 🎨️ Deterministic RGBA8 editing shared by browser tools and language-neutral conformance cases. */
import { segmentCoverage, type StrokePen } from "../🖊️pressure/🟦️.ts";
import { effectWriter } from "../🎛️adjust/🟦️.ts";

export type PixelImage = { width: number; height: number; pixels: Uint8Array };
export type PixelColor = readonly [number, number, number, number];
export type PixelPoint = readonly [number, number];
export type PixelOperation =
  | { kind: "invert" | "grayscale" | "clear" | "flipHorizontal" | "flipVertical" | "rotateClockwise" | "rotateCounterclockwise" }
  | { kind: "brightness" | "contrast" | "saturation" | "gamma" | "threshold" | "posterize" | "blur" | "sharpen"; value: number }
  | { kind: "resize"; width: number; height: number; sampling: "nearest" | "bilinear" }
  | { kind: "crop"; x: number; y: number; width: number; height: number }
  | { kind: "fill"; color: PixelColor }
  | { kind: "alphaFill"; alpha: number; opacity: number }
  | ({ kind: "stroke"; points: readonly PixelPoint[]; erase: boolean } & PixelBrush)
  | ({ kind: "alphaStroke"; points: readonly PixelPoint[] } & PixelAlphaBrush);
export type SelectionShape =
  | { kind: "rectangle" | "ellipse"; x: number; y: number; width: number; height: number }
  | { kind: "polygon"; points: readonly PixelPoint[] };
export type SelectionMerge = "replace" | "add" | "subtract" | "intersect";
export type PixelProgress = { completed: number; total: number; done: boolean };
export type PixelEditOptions = { selection?: Uint8Array; signal?: AbortSignal; chunkPixels?: number; onProgress?: (progress: PixelProgress) => void };
export type PixelBrush = { size: number; opacity: number; hardness: number; color: PixelColor; erase?: boolean; pen?: StrokePen };
export type PixelAlphaBrush = { size: number; opacity: number; hardness: number; alpha: number; pen?: StrokePen };
export const MAX_IMAGE_SIDE = 16384;
export const MAX_IMAGE_PIXELS = 16 * 1024 * 1024;

const kernels = new WeakMap<object, ReturnType<typeof effectWriter>>();
function kernelPixel(operation: PixelOperation & { value: number }, original: PixelColor): PixelColor {
  let kernel = kernels.get(operation);
  if (!kernel) kernels.set(operation, kernel = effectWriter(operation.kind === "threshold" ? { kind: "threshold", level: operation.value } : { kind: "posterize", levels: operation.value }));
  const pixel = Uint8Array.from(original);
  kernel(pixel, 0, 0, 0, 255);
  return [pixel[0]!, pixel[1]!, pixel[2]!, pixel[3]!];
}

const byte = (value: number) => Math.round(Math.max(0, Math.min(255, value)));
const bounded = (value: number, min: number, max: number) => Number.isFinite(value) && value >= min && value <= max;
const invalid = (message: string): never => { throw new RangeError(message); };
const aborted = (): never => { throw new DOMException("Pixel operation cancelled", "AbortError"); };
const yieldTurn = () => new Promise<void>(resolve => setTimeout(resolve, 0));

export function validateExtent(width: number, height: number): number {
  if (!Number.isInteger(width) || !Number.isInteger(height) || !bounded(width, 1, MAX_IMAGE_SIDE) || !bounded(height, 1, MAX_IMAGE_SIDE) || width * height > MAX_IMAGE_PIXELS) invalid("Image extent exceeds the pixel budget");
  return width * height;
}

export function validateImage(image: PixelImage): void {
  if (!(image.pixels instanceof Uint8Array) || image.pixels.length !== validateExtent(image.width, image.height) * 4) invalid("RGBA8 length does not match image extent");
}

function validateMask(mask: Uint8Array | undefined, count: number): void {
  if (mask !== undefined && (!(mask instanceof Uint8Array) || mask.length !== count)) invalid("Selection extent does not match image");
}

function validateColor(color: PixelColor): void {
  if (color.length !== 4 || color.some(v => !Number.isInteger(v) || !bounded(v, 0, 255))) invalid("Color must contain four byte channels");
}

function sample(image: PixelImage, x: number, y: number): PixelColor {
  const index = (Math.max(0, Math.min(image.height - 1, y)) * image.width + Math.max(0, Math.min(image.width - 1, x))) * 4;
  return [image.pixels[index]!, image.pixels[index + 1]!, image.pixels[index + 2]!, image.pixels[index + 3]!];
}

function weightedSample(image: PixelImage, x: number, y: number): PixelColor {
  const x0 = Math.floor(x), y0 = Math.floor(y), fx = x - x0, fy = y - y0;
  const samples = [sample(image,x0,y0),sample(image,x0+1,y0),sample(image,x0,y0+1),sample(image,x0+1,y0+1)];
  const weights = [(1-fx)*(1-fy),fx*(1-fy),(1-fx)*fy,fx*fy];
  let alpha = 0;
  const rgb = [0,0,0];
  for (let i = 0; i < 4; i++) {
    const a = samples[i]![3] * weights[i]!;
    alpha += a;
    for (let c = 0; c < 3; c++) rgb[c]! += samples[i]![c]! * a;
  }
  return alpha > 0 ? [byte(rgb[0]! / alpha),byte(rgb[1]! / alpha),byte(rgb[2]! / alpha),byte(alpha)] : [0,0,0,0];
}

export function sourceOver(destination: PixelColor, source: PixelColor, opacity = 1): PixelColor {
  const sa = source[3] / 255 * opacity, da = destination[3] / 255, alpha = sa + da * (1-sa);
  if (alpha === 0) return [0,0,0,0];
  return [byte((source[0]*sa+destination[0]*da*(1-sa))/alpha),byte((source[1]*sa+destination[1]*da*(1-sa))/alpha),byte((source[2]*sa+destination[2]*da*(1-sa))/alpha),byte(alpha*255)];
}

function dimensions(image: PixelImage, operation: PixelOperation): readonly [number, number] {
  if (operation.kind === "rotateClockwise" || operation.kind === "rotateCounterclockwise") return [image.height, image.width];
  if (operation.kind === "resize" || operation.kind === "crop") return [operation.width, operation.height];
  return [image.width, image.height];
}

function validateOperation(image: PixelImage, operation: PixelOperation, selected: boolean): void {
  if (!operation || typeof operation !== "object") invalid("Pixel operation is required");
  const numeric: Record<string, readonly [number, number]> = { brightness:[-1,1],contrast:[-1,1],saturation:[-1,1],gamma:[0.01,10],threshold:[0,255],posterize:[2,256],blur:[0,16],sharpen:[0,5] };
  if ("value" in operation) {
    const range = numeric[operation.kind];
    if (!range || !bounded(operation.value,range[0],range[1])) invalid("Invalid filter parameter");
    if (["blur","threshold","posterize"].includes(operation.kind) && !Number.isInteger(operation.value)) invalid("Filter parameter must be an integer");
  } else if (operation.kind === "stroke" || operation.kind === "alphaStroke") {
    validateBrush(operation.points,operation);
  } else if (operation.kind === "alphaFill") {
    if (!Number.isInteger(operation.alpha) || !bounded(operation.alpha,0,255) || !bounded(operation.opacity,0,1)) invalid("Invalid alpha fill");
  } else if (operation.kind === "fill") validateColor(operation.color);
  else if (operation.kind === "crop") {
    if (![operation.x,operation.y].every(v => Number.isInteger(v) && v >= 0) || operation.x + operation.width > image.width || operation.y + operation.height > image.height) invalid("Crop lies outside image");
  } else if (operation.kind === "resize") {
    if (!["nearest","bilinear"].includes(operation.sampling)) invalid("Unknown resize sampling");
  } else if (!["invert","grayscale","clear","flipHorizontal","flipVertical","rotateClockwise","rotateCounterclockwise"].includes(operation.kind)) invalid("Unknown pixel operation");
  const [width,height] = dimensions(image,operation);
  validateExtent(width,height);
  if (selected && ["crop","resize","flipHorizontal","flipVertical","rotateClockwise","rotateCounterclockwise"].includes(operation.kind)) invalid("Geometry operations require an unrestricted image");
}

function filtered(image: PixelImage, x: number, y: number, operation: PixelOperation, coverage = 1): PixelColor {
  const original = sample(image,x,y);
  if (operation.kind === "alphaFill") return [original[0],original[1],original[2],byte(original[3]+(operation.alpha-original[3])*operation.opacity*coverage)];
  if (operation.kind === "clear") return [0,0,0,0];
  if (operation.kind === "fill") return sourceOver(original,operation.color,coverage);
  if (operation.kind === "stroke" || operation.kind === "alphaStroke") {
    let amount=0;
    for(let i=0;i<operation.points.length;i++) amount=Math.max(amount,segmentCoverage(operation.points,operation.pen,operation.size,operation.hardness,x+0.5,y+0.5,i));
    const opacity=amount/255*operation.opacity*coverage;
    return brushPixel(original,operation,opacity);
  }
  if (operation.kind === "flipHorizontal") return sample(image,image.width-x-1,y);
  if (operation.kind === "flipVertical") return sample(image,x,image.height-y-1);
  if (operation.kind === "rotateClockwise") return sample(image,y,image.height-x-1);
  if (operation.kind === "rotateCounterclockwise") return sample(image,image.width-y-1,x);
  if (operation.kind === "crop") return sample(image,x+operation.x,y+operation.y);
  if (operation.kind === "resize") {
    if (operation.sampling === "nearest") return sample(image,Math.floor((x+0.5)*image.width/operation.width),Math.floor((y+0.5)*image.height/operation.height));
    return weightedSample(image,(x+0.5)*image.width/operation.width-0.5,(y+0.5)*image.height/operation.height-0.5);
  }
  if (operation.kind === "blur" || operation.kind === "sharpen") return original;
  if (operation.kind === "threshold" || operation.kind === "posterize") return kernelPixel(operation as PixelOperation & { value: number }, original);
  const luma = 0.2126*original[0]+0.7152*original[1]+0.0722*original[2];
  const map = (v: number): number => {
    switch (operation.kind) {
      case "invert": return 255-v;
      case "grayscale": return luma;
      case "brightness": return v+operation.value*255;
      case "contrast": return (v-127.5)*exp2(operation.value*4)+127.5;
      case "saturation": return luma+(v-luma)*(operation.value+1);
      case "gamma": return 255*power(v/255,1/operation.value);
    }
    return invalid("Unknown color operation");
  };
  return [byte(map(original[0])),byte(map(original[1])),byte(map(original[2])),original[3]];
}

const bits = new DataView(new ArrayBuffer(8));
/** 🧮️ `2^t` from additions, multiplications and divisions only, with the bits of the Rust twin on every platform. */
export function exp2(t: number): number {
  const clamped = Math.max(-1022,Math.min(1023,t)), whole = Math.floor(clamped+0.5), part = (clamped-whole)*Math.LN2;
  let series = 1;
  for (let term = 13; term >= 1; term--) series = 1+series*part/term;
  bits.setBigUint64(0,BigInt(1023+whole)<<52n);
  return series*bits.getFloat64(0);
}

/** 🧮️ `base^exponent` for a non-negative normal base and a positive exponent, by the same rule as `exp2`. */
export function power(base: number, exponent: number): number {
  if (base <= 0) return 0;
  bits.setFloat64(0,base);
  const raw = bits.getBigUint64(0);
  let whole = Number((raw>>52n)&0x7ffn)-1023;
  bits.setBigUint64(0,(raw&0x000fffffffffffffn)|(1023n<<52n));
  let mantissa = bits.getFloat64(0);
  if (mantissa > Math.SQRT2) { mantissa *= 0.5; whole += 1; }
  const ratio = (mantissa-1)/(mantissa+1), square = ratio*ratio;
  let series = 0;
  for (let term = 11; term >= 0; term--) series = series*square+1/(2*term+1);
  return exp2(exponent*(whole+2*ratio*series/Math.LN2));
}

/** 🔲️ The box radius of an operation that reads the pixels around each pixel, zero for every other. */
function boxRadius(operation: PixelOperation): number {
  if (operation.kind === "blur") return operation.value;
  return operation.kind === "sharpen" && operation.value > 0 ? 1 : 0;
}

/** 🪟️ The alpha-weighted colour sums and the alpha sum of the square around a pixel, edges clamped: one sum per column over
 * the rows around the row, and one window over the columns around the pixel, so a pixel costs the same at every radius.
 * Pixels are visited row by row, left to right. */
class BoxSums {
  private columns: Uint32Array;
  private window = [0, 0, 0, 0];
  private image: PixelImage;
  private radius: number;
  constructor(image: PixelImage, radius: number) {
    this.image = image;
    this.radius = radius;
    this.columns = new Uint32Array(image.width * 4);
  }
  private addRow(y: number, sign: number): void {
    const {width, height, pixels} = this.image;
    const row = Math.max(0, Math.min(height - 1, y)) * width * 4;
    for (let at = 0; at < width * 4; at += 4) {
      const alpha = pixels[row + at + 3]!;
      for (let c = 0; c < 3; c++) this.columns[at + c]! += sign * pixels[row + at + c]! * alpha;
      this.columns[at + 3]! += sign * alpha;
    }
  }
  private column(x: number): number {
    return Math.max(0, Math.min(this.image.width - 1, x)) * 4;
  }
  at(x: number, y: number): readonly number[] {
    const radius = this.radius;
    if (x > 0) {
      const enter = this.column(x + radius), leave = this.column(x - radius - 1);
      for (let c = 0; c < 4; c++) this.window[c]! += this.columns[enter + c]! - this.columns[leave + c]!;
      return this.window;
    }
    if (y === 0) for (let dy = -radius; dy <= radius; dy++) this.addRow(dy, 1);
    else {
      this.addRow(y + radius, 1);
      this.addRow(y - radius - 1, -1);
    }
    this.window = [0, 0, 0, 0];
    for (let dx = -radius; dx <= radius; dx++) for (let c = 0; c < 4; c++) this.window[c]! += this.columns[this.column(dx) + c]!;
    return this.window;
  }
}

/** 🎚️ The one box law of blur and sharpen: blur takes the alpha-weighted colour mean and the alpha mean of the square,
 * sharpen pushes the pixel away from that colour mean and keeps its alpha. */
function kernelColor(operation: PixelOperation & { value: number }, original: PixelColor, sums: readonly number[]): PixelColor {
  const mean = [0, 1, 2].map(c => sums[3]! > 0 ? sums[c]! / sums[3]! : 0);
  if (operation.kind === "blur") return [byte(mean[0]!), byte(mean[1]!), byte(mean[2]!), byte(sums[3]! / (operation.value * 2 + 1) ** 2)];
  const sharpened = (c: number) => byte(original[c]! + operation.value * (original[c]! - mean[c]!));
  return [sharpened(0), sharpened(1), sharpened(2), original[3]];
}

/** 🧵️ An owned unpublished candidate; callers retain the source until completion. */
export class PixelEditJob {
  private source: PixelImage;
  private output: PixelImage;
  private operation: PixelOperation;
  private selection?: Uint8Array;
  private cursor = 0;
  private cancelled = false;
  private sums?: BoxSums;
  constructor(image: PixelImage, operation: PixelOperation, selection?: Uint8Array) {
    validateImage(image);
    validateMask(selection,image.width*image.height);
    validateOperation(image,operation,selection !== undefined);
    this.source = { ...image, pixels: image.pixels.slice() };
    this.operation = structuredClone(operation);
    this.selection = selection?.slice();
    const [width,height] = dimensions(image,operation);
    this.output = {width,height,pixels:new Uint8Array(width*height*4)};
    if (boxRadius(this.operation) > 0) this.sums = new BoxSums(this.source,boxRadius(this.operation));
  }
  advance(pixelBudget = 4096): PixelProgress {
    if (this.cancelled) aborted();
    if (!Number.isInteger(pixelBudget) || !bounded(pixelBudget,1,65536)) invalid("Pixel budget must be 1–65536");
    const total = this.output.width*this.output.height;
    const end = Math.min(total,this.cursor+pixelBudget);
    for (; this.cursor < end; this.cursor++) {
      const x = this.cursor%this.output.width, y = Math.floor(this.cursor/this.output.width);
      const coverage = (this.selection?.[this.cursor] ?? 255)/255;
      const before = sample(this.source,x,y);
      const sums = this.sums?.at(x,y);
      const after = coverage === 0 ? before : sums ? kernelColor(this.operation as PixelOperation & { value: number },before,sums) : filtered(this.source,x,y,this.operation,coverage);
      const mix = this.operation.kind === "fill" || this.operation.kind === "stroke" || this.operation.kind === "alphaStroke" || this.operation.kind === "alphaFill" ? 1 : coverage;
      for (let c = 0; c < 4; c++) this.output.pixels[this.cursor*4+c] = byte(before[c]!+(after[c]!-before[c]!)*mix);
      if (this.operation.kind === "clear" && coverage > 0 && coverage < 1) {
        for (let c = 0; c < 3; c++) this.output.pixels[this.cursor*4+c] = this.output.pixels[this.cursor*4+3] ? before[c]! : 0;
      }
    }
    return {completed:this.cursor,total,done:this.cursor === total};
  }
  cancel(): void {
    this.cancelled = true;
    this.output.pixels = new Uint8Array();
    this.source.pixels = new Uint8Array();
    this.selection = undefined;
    this.sums = undefined;
  }
  result(): PixelImage {
    if (this.cancelled) aborted();
    if (this.cursor !== this.output.width*this.output.height) throw new Error("Pixel operation is incomplete");
    return {...this.output,pixels:this.output.pixels.slice()};
  }
}

export async function editImage(image: PixelImage, operation: PixelOperation, options: PixelEditOptions = {}): Promise<PixelImage> {
  if (options.signal?.aborted) aborted();
  if(operation.kind === "stroke") return paintStroke(image,operation.points,operation,options);
  if(operation.kind === "alphaStroke") return paintAlphaStroke(image,operation.points,operation,options);
  const job = new PixelEditJob(image,operation,options.selection);
  try {
    while (true) {
      if (options.signal?.aborted) aborted();
      const progress = job.advance(options.chunkPixels ?? (operation.kind === "blur" ? 128 : 4096));
      options.onProgress?.(progress);
      if (options.signal?.aborted) aborted();
      if (progress.done) return job.result();
      await yieldTurn();
    }
  } catch (error) {
    job.cancel();
    throw error;
  }
}

function validateShape(shape:SelectionShape):void {
  if (shape.kind === "polygon") {
    if (shape.points.length < 3 || shape.points.length > 32768 || shape.points.some(p => p.length !== 2 || !p.every(Number.isFinite))) invalid("Polygon needs 3–4096 finite points");
  } else if (!["rectangle","ellipse"].includes(shape.kind) || ![shape.x,shape.y,shape.width,shape.height].every(Number.isFinite)) invalid("Invalid selection shape");
}

/** 🪢️ Scanline selection rasterization with bounded row grants. */
export class PixelSelectionJob {
  private mask:Uint8Array;
  private row=0;
  private cancelled=false;
  private shape:SelectionShape;
  private width:number;private height:number;
  constructor(width:number,height:number,shape:SelectionShape) {
    this.width=width;
    this.height=height;
    validateShape(shape);
    this.mask=new Uint8Array(validateExtent(width,height));this.shape=structuredClone(shape);
  }
  advance(rows=16):PixelProgress {
    if(this.cancelled) aborted();
    if(!Number.isInteger(rows)||!bounded(rows,1,64)) invalid("Selection grant must be 1–64 rows");
    const end=Math.min(this.height,this.row+rows),shape=this.shape;
    for(;this.row<end;this.row++) {
      const y=this.row+0.5;
      const fill=(left:number,right:number,inclusive=false)=>{
        const from=Math.max(0,Math.min(this.width,Math.ceil(left-0.5)));
        const to=Math.max(from,Math.min(this.width,inclusive?Math.floor(right-0.5)+1:Math.ceil(right-0.5)));
        this.mask.fill(255,this.row*this.width+from,this.row*this.width+to);
      };
      if(shape.kind==="polygon") {
        const intersections:number[]=[];
        for(let i=0,j=shape.points.length-1;i<shape.points.length;j=i++) {
          const a=shape.points[i]!,b=shape.points[j]!;
          if((a[1]>y)!==(b[1]>y)) intersections.push((b[0]-a[0])*(y-a[1])/(b[1]-a[1])+a[0]);
        }
        intersections.sort((a,b)=>a-b);
        for(let i=0;i+1<intersections.length;i+=2) fill(intersections[i]!,intersections[i+1]!);
      } else {
        const left=Math.min(shape.x,shape.x+shape.width),top=Math.min(shape.y,shape.y+shape.height),w=Math.abs(shape.width),h=Math.abs(shape.height);
        if(w===0||h===0||y<top||y>top+h) continue;
        if(shape.kind==="rectangle") {if(y<top+h)fill(left,left+w);}
        else {
          const radius=w/2*Math.sqrt(Math.max(0,1-((y-top-h/2)/(h/2))**2));
          fill(left+w/2-radius,left+w/2+radius,true);
        }
      }
    }
    return {completed:this.row,total:this.height,done:this.row===this.height};
  }
  result():Uint8Array {
    if(this.cancelled) aborted();
    if(this.row!==this.height) throw new Error("Selection is incomplete");
    return this.mask.slice();
  }
  cancel():void {this.cancelled=true;this.mask=new Uint8Array();}
}

export function selectionMask(width:number,height:number,shape:SelectionShape):Uint8Array {
  const job=new PixelSelectionJob(width,height,shape);
  while(!job.advance(64).done) {}
  return job.result();
}

export async function selectPixels(width:number,height:number,shape:SelectionShape,options:PixelEditOptions={}):Promise<Uint8Array> {
  if(options.signal?.aborted) aborted();
  const job=new PixelSelectionJob(width,height,shape);
  try {
    while(true) {
      if(options.signal?.aborted) aborted();
      const progress=job.advance();options.onProgress?.(progress);
      if(options.signal?.aborted) aborted();
      if(progress.done) return job.result();
      await yieldTurn();
    }
  } catch(error) {job.cancel();throw error;}
}

export class SelectionCombineJob {
  private output:Uint8Array;
  private cursor=0;
  private cancelled=false;
  private readonly current:Uint8Array|undefined;private readonly next:Uint8Array;private readonly mode:SelectionMerge;
  constructor(current:Uint8Array|undefined,next:Uint8Array,mode:SelectionMerge) {
    this.current=current;
    this.next=next;
    this.mode=mode;
    if(!(next instanceof Uint8Array)||next.length<1||next.length>MAX_IMAGE_PIXELS) invalid("Selection exceeds the pixel budget");
    validateMask(current,next.length);
    if(!["replace","add","subtract","intersect"].includes(mode)) invalid("Unknown selection merge");
    this.output=new Uint8Array(next.length);
  }
  advance(pixelBudget=32768):PixelProgress {
    if(this.cancelled) aborted();
    if(!Number.isSafeInteger(pixelBudget)||pixelBudget<0) invalid("Invalid selection work budget");
    const end=Math.min(this.next.length,this.cursor+Math.min(pixelBudget,32768));
    for(;this.cursor<end;this.cursor++) {
      const a=this.current?.[this.cursor]??0,b=this.next[this.cursor]!;
      this.output[this.cursor]=this.mode==="replace"?b:this.mode==="add"?Math.max(a,b):this.mode==="subtract"?Math.max(0,a-b):Math.min(a,b);
    }
    return {completed:this.cursor,total:this.next.length,done:this.cursor===this.next.length};
  }
  cancel():void {this.cancelled=true;this.output=new Uint8Array();}
  result():Uint8Array {
    if(this.cancelled) aborted();
    if(this.cursor!==this.next.length) invalid("Selection combination is incomplete");
    return this.output;
  }
}
export async function combineSelections(current:Uint8Array|undefined,next:Uint8Array,mode:SelectionMerge,options:PixelEditOptions={}):Promise<Uint8Array> {
  if(options.signal?.aborted) aborted();
  const budget=options.chunkPixels??32768;
  if(!Number.isSafeInteger(budget)||budget<1) invalid("Invalid selection work budget");
  const job=new SelectionCombineJob(current,next,mode);
  try {
    while(true) {
      if(options.signal?.aborted) aborted();
      const progress=job.advance(budget);options.onProgress?.(progress);
      if(options.signal?.aborted) aborted();
      if(progress.done) return job.result();
      await yieldTurn();
    }
  } catch(error) {job.cancel();throw error;}
}

export async function floodSelection(image: PixelImage, x: number, y: number, tolerance: number, options: PixelEditOptions = {}): Promise<Uint8Array> {
  validateImage(image);
  validateMask(options.selection,image.width*image.height);
  if (!Number.isInteger(x) || !Number.isInteger(y) || !bounded(x,0,image.width-1) || !bounded(y,0,image.height-1) || !bounded(tolerance,0,255)) invalid("Invalid flood selection seed or tolerance");
  if (options.signal?.aborted) aborted();
  image={...image,pixels:image.pixels.slice()};
  options={...options,selection:options.selection?.slice()};
  const total = image.width*image.height, mask = new Uint8Array(total), seen = new Uint8Array(total), queue = new Uint32Array(total);
  const target = sample(image,x,y), seed = y*image.width+x;
  let head = 0, tail = 1;
  queue[0] = seed;
  seen[seed] = 1;
  const admit = (index: number) => {
    if (!seen[index]) { seen[index] = 1; queue[tail++] = index; }
  };
  while (head < tail) {
    const end = Math.min(tail,head+4096);
    for (; head < end; head++) {
      const index = queue[head]!, px = index%image.width, py = Math.floor(index/image.width);
      const color = sample(image,px,py);
      if (options.selection?.[index] === 0 || Math.max(...color.map((v,c) => Math.abs(v-target[c]!))) > tolerance) continue;
      mask[index] = options.selection?.[index] ?? 255;
      if (px > 0) admit(index-1);
      if (px+1 < image.width) admit(index+1);
      if (py > 0) admit(index-image.width);
      if (py+1 < image.height) admit(index+image.width);
    }
    options.onProgress?.({completed:head,total,done:head === tail});
    if (options.signal?.aborted) aborted();
    if (head < tail) await yieldTurn();
  }
  options.onProgress?.({completed:total,total,done:true});
  return mask;
}

function validateBrush(points:readonly PixelPoint[],brush:PixelBrush|PixelAlphaBrush):void {
  if("alpha" in brush) {if(!Number.isInteger(brush.alpha)||!bounded(brush.alpha,0,255))invalid("Alpha must be a byte");}
  else validateColor(brush.color);
  if (!bounded(brush.size,0.1,4096) || !bounded(brush.opacity,0,1) || !bounded(brush.hardness,0,1) || !points.length || points.length > 2048 || points.some(p => p.length !== 2 || !p.every(Number.isFinite))) invalid("Invalid brush stroke");
}

/** 🔲️ A pixel-aligned rectangle of an image. */
export type PixelRect = { x: number; y: number; width: number; height: number };

/** 📏️ Every pixel a brush of `size` along `points` can reach on a `width × height` image: the union of each segment's box
 * widened by the radius and clipped to the image — exactly the rectangles `paintStroke` walks; `null` when the stroke lies
 * wholly outside. Twin of the Rust `stroke_bounds` the replayed raster stroke leaf paints over. */
export function strokeBounds(points: readonly PixelPoint[], size: number, width: number, height: number): PixelRect | null {
  if (width <= 0 || height <= 0) return null;
  const radius = size/2;
  let bounds: [number, number, number, number] | null = null;
  for (let segment = 0; segment < points.length; segment++) {
    const from = points[Math.max(0,segment-1)]!, to = points[segment]!;
    const left = Math.max(0,Math.floor(Math.min(from[0],to[0])-radius)), right = Math.min(width-1,Math.ceil(Math.max(from[0],to[0])+radius));
    const top = Math.max(0,Math.floor(Math.min(from[1],to[1])-radius)), bottom = Math.min(height-1,Math.ceil(Math.max(from[1],to[1])+radius));
    if (left > right || top > bottom) continue;
    bounds = bounds === null ? [left,top,right,bottom] : [Math.min(bounds[0],left),Math.min(bounds[1],top),Math.max(bounds[2],right),Math.max(bounds[3],bottom)];
  }
  return bounds === null ? null : {x:bounds[0],y:bounds[1],width:bounds[2]-bounds[0]+1,height:bounds[3]-bounds[1]+1};
}

export async function paintStroke(image: PixelImage, points: readonly PixelPoint[], brush: PixelBrush, options: PixelEditOptions = {}): Promise<PixelImage> {
  return paintBrush(image,points,brush,options);
}

/** 🎭️ Paint coverage independently of RGB, including fully hidden pixels. */
export async function paintAlphaStroke(image:PixelImage,points:readonly PixelPoint[],brush:PixelAlphaBrush,options:PixelEditOptions={}):Promise<PixelImage> {
  return paintBrush(image,points,brush,options);
}

function brushPixel(before:PixelColor,brush:PixelBrush|PixelAlphaBrush,amount:number):PixelColor {
  if(amount===0)return before;
  if("alpha" in brush)return [before[0],before[1],before[2],byte(before[3]+(brush.alpha-before[3])*amount)];
  if(!brush.erase)return sourceOver(before,brush.color,amount);
  const alpha=byte(before[3]*(1-amount));
  return alpha>0?[before[0],before[1],before[2],alpha]:[0,0,0,0];
}

/** 🖌️ [`paintStroke`] and [`paintAlphaStroke`] in place and at once, for a preview that has to show a finished stroke in the
 * same frame: the same coverage and the same pixel law over only the stroke's own rectangle, which it answers. */
export function applyStroke(image: PixelImage, points: readonly PixelPoint[], brush: PixelBrush | PixelAlphaBrush, selection?: Uint8Array): PixelRect | null {
  validateImage(image);
  validateMask(selection,image.width*image.height);
  validateBrush(points,brush);
  const rect = strokeBounds(points,brush.size,image.width,image.height), radius = brush.size/2;
  if (!rect) return null;
  const coverage = new Uint8Array(rect.width*rect.height);
  for (let segment = 0; segment < points.length; segment++) {
    const from = points[Math.max(0,segment-1)]!, to = points[segment]!;
    const minX = Math.max(rect.x,Math.floor(Math.min(from[0],to[0])-radius)), maxX = Math.min(rect.x+rect.width-1,Math.ceil(Math.max(from[0],to[0])+radius));
    const minY = Math.max(rect.y,Math.floor(Math.min(from[1],to[1])-radius)), maxY = Math.min(rect.y+rect.height-1,Math.ceil(Math.max(from[1],to[1])+radius));
    for (let y = minY; y <= maxY; y++) for (let x = minX; x <= maxX; x++) {
      const at = (y-rect.y)*rect.width+x-rect.x;
      if (coverage[at] === 255) continue;
      const amount = segmentCoverage(points,brush.pen,brush.size,brush.hardness,x+0.5,y+0.5,segment);
      if (amount > coverage[at]!) coverage[at] = amount;
    }
  }
  for (let at = 0; at < coverage.length; at++) {
    if (coverage[at] === 0) continue;
    const x = rect.x+at%rect.width, y = rect.y+Math.floor(at/rect.width), index = y*image.width+x;
    const amount = coverage[at]!/255*(selection?.[index] ?? 255)/255*brush.opacity;
    if (amount !== 0) image.pixels.set(brushPixel(sample(image,x,y),brush,amount),index*4);
  }
  return rect;
}

async function paintBrush(image:PixelImage,points:readonly PixelPoint[],brush:PixelBrush|PixelAlphaBrush,options:PixelEditOptions):Promise<PixelImage> {
  validateImage(image);
  validateMask(options.selection,image.width*image.height);
  validateBrush(points,brush);
  if (options.signal?.aborted) aborted();
  image={...image,pixels:image.pixels.slice()};
  points=structuredClone(points);brush=structuredClone(brush);
  options={...options,selection:options.selection?.slice()};
  const pixels = image.pixels.slice(), coverage = new Uint8Array(image.width*image.height), radius = brush.size/2;
  for (let segment = 0; segment < points.length; segment++) {
    const from = points[Math.max(0,segment-1)]!, to = points[segment]!;
    const minX = Math.max(0,Math.floor(Math.min(from[0],to[0])-radius)), maxX = Math.min(image.width-1,Math.ceil(Math.max(from[0],to[0])+radius));
    const minY = Math.max(0,Math.floor(Math.min(from[1],to[1])-radius)), maxY = Math.min(image.height-1,Math.ceil(Math.max(from[1],to[1])+radius));
    for (let y = minY; y <= maxY; y++) {
      for (let x = minX; x <= maxX; x++) {
        const amount = segmentCoverage(points,brush.pen,brush.size,brush.hardness,x+0.5,y+0.5,segment);
        const index = y*image.width+x;
        coverage[index] = Math.max(coverage[index]!,amount);
      }
      if ((y-minY)%16 === 15) {
        if (options.signal?.aborted) aborted();
        await yieldTurn();
      }
    }
    options.onProgress?.({completed:segment+1,total:points.length+1,done:false});
    if (options.signal?.aborted) aborted();
    if (segment%32 === 31) await yieldTurn();
  }
  for (let index = 0; index < coverage.length; index++) {
    if (index%65536 === 65535) {
      if (options.signal?.aborted) aborted();
      await yieldTurn();
    }
    const amount = coverage[index]!/255*(options.selection?.[index] ?? 255)/255*brush.opacity;
    if (amount === 0) continue;
    const before = sample(image,index%image.width,Math.floor(index/image.width));
    pixels.set(brushPixel(before,brush,amount),index*4);
  }
  options.onProgress?.({completed:points.length+1,total:points.length+1,done:true});
  if (options.signal?.aborted) aborted();
  return {width:image.width,height:image.height,pixels};
}

export{FloodRegionCursor}from"./🪣️flood/🟦️.ts";
export type{FloodSource}from"./🪣️flood/🟦️.ts";
