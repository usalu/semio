/** 📐 Floored affine interpolation of the exact prepared IEEE-754 texture coordinates. */
export function texelFloor(a:number,b:number,c:number,area:number){
 if(a===b&&b===c){const constant=Math.floor(a);return ()=>constant;}
 const scale=Math.max(Math.abs(a),Math.abs(b),Math.abs(c));
 if(Number.isInteger(a)&&Number.isInteger(b)&&Number.isInteger(c)&&area*scale<=2**52){
  return (wa:number,wb:number,wc:number)=>{
   const numerator=wa*a+wb*b+wc*c,remainder=numerator%area;
   return (numerator-remainder)/area-(remainder<0?1:0);
  };
 }
 const tolerance=16*Number.EPSILON*Math.max(1,scale);
 let exact:((wa:number,wb:number,wc:number)=>number)|undefined;
 return (wa:number,wb:number,wc:number)=>{
  const approximate=(wa*a+wb*b+wc*c)/area;
  if(Math.abs(Math.round(approximate)-approximate)>tolerance)return Math.floor(approximate);
  exact??=dyadicFloor(a,b,c,area);
  return exact(wa,wb,wc);
 };
}

const bits=new DataView(new ArrayBuffer(8)),fractionMask=(1n<<52n)-1n;
function dyadic(value:number):readonly [digits:bigint,exponent:number]{
 if(value===0)return [0n,0];
 bits.setFloat64(0,value);
 const raw=bits.getBigUint64(0),exponent=Number((raw>>52n)&2047n),fraction=raw&fractionMask;
 const digits=exponent===0?fraction:(1n<<52n)|fraction;
 return [value<0?-digits:digits,exponent===0?-1074:exponent-1075];
}

function dyadicFloor(a:number,b:number,c:number,area:number){
 const [da,ea]=dyadic(a),[db,eb]=dyadic(b),[dc,ec]=dyadic(c);
 const unit=Math.min(0,ea,eb,ec);
 const ia=da<<BigInt(ea-unit),ib=db<<BigInt(eb-unit),ic=dc<<BigInt(ec-unit),divisor=BigInt(area)<<BigInt(-unit);
 return (wa:number,wb:number,wc:number)=>{
  const numerator=BigInt(wa)*ia+BigInt(wb)*ib+BigInt(wc)*ic;
  const quotient=numerator/divisor;
  return Number(quotient-(numerator<0n&&numerator%divisor!==0n?1n:0n));
 };
}
