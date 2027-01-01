/** 🌓 Classifies a verified triangle's positive side for the existing orthographic view. */
type Point=readonly [number,number,number];
type Triangle=readonly [Point,Point,Point];
type Camera=Readonly<{yaw:number;pitch:number;zoom:number}>;
type Input=Readonly<{source:Triangle;fragment:Triangle;projected:Triangle;camera:Camera;verifiedPositiveWinding:boolean;verifiedFragment:boolean;verifiedProjection:boolean}>;
type IPoint=readonly [bigint,bigint,bigint];
const bits=new DataView(new ArrayBuffer(8)),shift=116n,scale=1n<<shift;
function exact(value:number):bigint|undefined{
 if(!Number.isFinite(value)||Math.abs(value)>2**30)return;
 if(value===0)return 0n;
 bits.setFloat64(0,value,false);const raw=bits.getBigUint64(0,false),exponent=Number((raw>>52n)&2047n),fraction=raw&((1n<<52n)-1n);
 if(exponent===0||exponent===2047)return;
 const power=exponent-1023-52+Number(shift);if(power<0)return;
 const magnitude=((1n<<52n)|fraction)<<BigInt(power);return raw>>63n?-magnitude:magnitude;
}
function point(value:Point):IPoint|undefined{
 if(!Array.isArray(value)||value.length!==3)return;const x=exact(value[0]),y=exact(value[1]),z=exact(value[2]);if(x===undefined||y===undefined||z===undefined)return;return [x,y,z];
}
const subtract=(a:IPoint,b:IPoint):IPoint=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]];
const cross=(a:IPoint,b:IPoint):IPoint=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
const sign=(v:bigint)=>v>0n?1:v<0n?-1:0;
function triple(value:Triangle):[IPoint,IPoint,IPoint]|undefined{
 if(!Array.isArray(value)||value.length!==3)return;const a=point(value[0]),b=point(value[1]),c=point(value[2]);if(!a||!b||!c)return;return [a,b,c];
}
function worldSide(value:[IPoint,IPoint,IPoint],direction:IPoint):number{
 const n=cross(subtract(value[1],value[0]),subtract(value[2],value[0]));return sign(n[0]*direction[0]+n[1]*direction[1]+n[2]*direction[2]);
}
/** 🔒 Uses exact binary-input determinants; caller supplies independently verified provenance. */
export function positiveTextureSide(input:Input):"positive"|"negative"|"indeterminate"{
 if(input?.verifiedPositiveWinding!==true||input.verifiedFragment!==true||input.verifiedProjection!==true||!input.camera||!Number.isFinite(input.camera.yaw)||!Number.isFinite(input.camera.pitch)||!Number.isFinite(input.camera.zoom)||!(input.camera.zoom>0))return "indeterminate";
 const cy=exact(Math.cos(input.camera.yaw)),sy=exact(Math.sin(input.camera.yaw)),cp=exact(Math.cos(input.camera.pitch)),sp=exact(Math.sin(input.camera.pitch));
 const source=triple(input.source),fragment=triple(input.fragment),projected=triple(input.projected);
 if(cy===undefined||sy===undefined||cp===undefined||sp===undefined||!source||!fragment||!projected)return "indeterminate";
 const view:IPoint=[sy*cp*scale,cy*cp*scale,sp*(cy*cy+sy*sy)];
 const original=worldSide(source,view),piece=worldSide(fragment,view);
 const [a,b,c]=projected,screen=sign((b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]));
 if(original===0||original!==piece||piece!==screen)return "indeterminate";
 return original>0?"positive":"negative";
}
