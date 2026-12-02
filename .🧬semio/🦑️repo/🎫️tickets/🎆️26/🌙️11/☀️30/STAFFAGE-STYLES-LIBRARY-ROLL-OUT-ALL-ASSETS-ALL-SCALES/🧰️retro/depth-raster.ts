/** 🧊 Orthographic triangle visibility for posed Retro volume proofs. */
import sharp from "sharp"

type Point = [number, number, number]
type Triangle = {tri: Point[], colour: string}
export async function renderDepth(polygons: Triangle[], width: number, height: number) {
  const scale = 2
  const w = width * scale, h = height * scale
  let xmin = Infinity, xmax = -Infinity, ymin = Infinity, ymax = -Infinity
  for (const {tri} of polygons) for (const [x,y] of tri) {
    xmin = Math.min(xmin,x); xmax = Math.max(xmax,x)
    ymin = Math.min(ymin,y); ymax = Math.max(ymax,y)
  }
  const pixels = Buffer.alloc(w*h*4)
  const depths = new Float64Array(w*h).fill(-Infinity)
  const factor = Math.min((w-8)/(xmax-xmin),(h-8)/(ymax-ymin))
  const project = ([x,y,z]: Point): Point => [(x-xmin)*factor+4,(ymax-y)*factor+4,z]
  for (const {tri,colour} of polygons) {
    const [a,b,c] = tri.map(project)
    const den = (b[1]-c[1])*(a[0]-c[0])+(c[0]-b[0])*(a[1]-c[1])
    if (Math.abs(den)<1e-10) continue
    const rgb = Number.parseInt(colour.slice(1),16)
    const x0=Math.max(0,Math.floor(Math.min(a[0],b[0],c[0]))), x1=Math.min(w-1,Math.ceil(Math.max(a[0],b[0],c[0])))
    const y0=Math.max(0,Math.floor(Math.min(a[1],b[1],c[1]))), y1=Math.min(h-1,Math.ceil(Math.max(a[1],b[1],c[1])))
    for (let y=y0;y<=y1;y++) for (let x=x0;x<=x1;x++) {
      const px=x+.5-c[0], py=y+.5-c[1]
      const u=((b[1]-c[1])*px+(c[0]-b[0])*py)/den
      const v=((c[1]-a[1])*px+(a[0]-c[0])*py)/den
      const t=1-u-v
      if (u<0 || v<0 || t<0) continue
      const z=u*a[2]+v*b[2]+t*c[2], index=y*w+x
      if (z<depths[index]) continue
      depths[index]=z
      pixels[index*4]=rgb>>16; pixels[index*4+1]=(rgb>>8)&255
      pixels[index*4+2]=rgb&255; pixels[index*4+3]=255
    }
  }
  return sharp(pixels,{raw:{width:w,height:h,channels:4}}).resize(width,height).png().toBuffer()
}
