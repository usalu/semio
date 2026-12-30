/** 🛤️ Evaluates bounded planar IFC alignment primitives from their authored start frames. */
export type PlanarPoint=readonly [number,number];
export type PlanarPrimitive={kind:"line"}|{kind:"circle";radius:number;sense:1|-1}|{kind:"clothoid";constant:number};
export interface PlanarPose {position:PlanarPoint; tangent:PlanarPoint; curvature:number}

function sinc(angle:number):number {
  return angle===0?1:Math.sin(angle)/angle;
}

function clothoidIntegral(phase:number):PlanarPoint {
  const phaseSquared=phase*phase;
  let real=1,imaginary=phase,along=real,across=imaginary/3;
  for(let n=1;n<10;n++){
    real*=(-phaseSquared)/((2*n-1)*(2*n));
    imaginary*=(-phaseSquared)/((2*n)*(2*n+1));
    along+=real/(4*n+1);
    across+=imaginary/(4*n+3);
  }
  return [along,across];
}

/** 🧭 Returns exact linear or circular evaluation, or a bounded inflection-origin clothoid series. */
export function planarPose(curve:PlanarPrimitive,origin:PlanarPoint,heading:PlanarPoint,distance:number):PlanarPose|undefined {
  const norm=Math.hypot(...heading);
  if(![...origin,norm,distance].every(Number.isFinite)||norm===0||distance<0)return;
  const x=heading[0]/norm,y=heading[1]/norm;
  let phase=0,along=distance,across=0,curvature=0;
  if(curve.kind==="circle"){
    if(!Number.isFinite(curve.radius)||curve.radius<=0)return;
    phase=curve.sense*(distance/curve.radius);
    if(Math.abs(phase)>2*Math.PI)return;
    along=distance*sinc(phase);
    across=distance*(phase/2)*sinc(phase/2)**2;
    curvature=curve.sense/curve.radius;
  }else if(curve.kind==="clothoid"){
    if(!Number.isFinite(curve.constant)||curve.constant===0)return;
    const parameter=distance/Math.abs(curve.constant);
    phase=Math.sign(curve.constant)*(parameter*parameter/2);
    if(Math.abs(phase)>0.5)return;
    const [u,v]=clothoidIntegral(phase);
    along=distance*u;
    across=distance*v;
    curvature=parameter/curve.constant;
  }
  const position:PlanarPoint=[origin[0]+x*along-y*across,origin[1]+y*along+x*across];
  const cosine=Math.cos(phase),sine=Math.sin(phase);
  const tangent:PlanarPoint=[x*cosine-y*sine,y*cosine+x*sine];
  if(![...position,...tangent,curvature].every(Number.isFinite))return;
  return {position,tangent,curvature};
}
