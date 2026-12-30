/** 🎯 Fits an oriented three-point circle with explicit numeric conditioning. */
export type CurvePoint3=[number,number,number];
export interface IfcCircularArc {
  readonly center:CurvePoint3;
  readonly radial:CurvePoint3;
  readonly transverse:CurvePoint3;
  readonly normal:CurvePoint3;
  readonly radius:number;
  readonly middle:number;
  readonly finish:number;
  readonly conditioning:number;
}

const sub=(a:CurvePoint3,b:CurvePoint3):CurvePoint3=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]];
const add=(a:CurvePoint3,b:CurvePoint3):CurvePoint3=>[a[0]+b[0],a[1]+b[1],a[2]+b[2]];
const mul=(a:CurvePoint3,n:number):CurvePoint3=>[a[0]*n,a[1]*n,a[2]*n];
const dot=(a:CurvePoint3,b:CurvePoint3):number=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
const cross=(a:CurvePoint3,b:CurvePoint3):CurvePoint3=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];

/** 🧭 Returns the oriented circle from first through middle to last. */
export function ifcCircularArc(first:CurvePoint3,control:CurvePoint3,last:CurvePoint3):IfcCircularArc|undefined {
  const u=sub(control,first),v=sub(last,first),extent=Math.max(...u.map(Math.abs),...v.map(Math.abs));
  if(!(extent>0)||!Number.isFinite(extent))return;
  const a=mul(u,1/extent),b=mul(v,1/extent),crossed=cross(a,b),square=dot(crossed,crossed);
  if(!Number.isFinite(square)||square<=1e-16)return;
  const offset=mul(add(mul(cross(b,crossed),dot(a,a)),mul(cross(crossed,a),dot(b,b))),extent/(2*square));
  const radius=Math.hypot(...offset),center=add(first,offset);
  if(!(radius>0)||!Number.isFinite(radius)||center.some(n=>!Number.isFinite(n)))return;
  const radial=mul(offset,-1/radius),conditioning=Math.sqrt(square),normal=mul(crossed,1/conditioning),transverse=cross(normal,radial);
  const angle=(point:CurvePoint3)=>{
    const direction=sub(point,center);
    return (Math.atan2(dot(direction,transverse),dot(direction,radial))+2*Math.PI)%(2*Math.PI);
  };
  const middle=angle(control),finish=angle(last),epsilon=128*Number.EPSILON;
  if(!(middle>epsilon&&finish>middle+epsilon&&finish<2*Math.PI-epsilon))return;
  return {center,radial,transverse,normal,radius,middle,finish,conditioning};
}
