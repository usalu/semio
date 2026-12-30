/** 🔬 Exact orientation of finite authored IFC planar coordinates. */
type PlanarPoint=readonly [number,number,...number[]];

const axisWord = new DataView(new ArrayBuffer(8));

function coordinateWord(value:number):readonly [bigint,number]{
 axisWord.setFloat64(0,value);
 const word=axisWord.getBigUint64(0), exponent=Number((word>>52n)&2047n);
 const fraction=word&4503599627370495n;
 const significand=exponent===0?fraction:4503599627370496n+fraction;
 return [(word>>63n)===0n?significand:-significand,(exponent||1)-1075];
}

/** 🧮 Test collinearity in the authored binary64 coordinates without a rounding tolerance. */
export function ifcPlanarCollinear(first:PlanarPoint,middle:PlanarPoint,last:PlanarPoint):boolean {
 if(first[0]===last[0])return middle[0]===first[0];
 if(first[1]===last[1])return middle[1]===first[1];
 const parts=[first[0],first[1],middle[0],middle[1],last[0],last[1]].map(coordinateWord);
 const exponent=Math.min(...parts.filter(([word])=>word!==0n).map(([,power])=>power));
 const [ax,ay,bx,by,cx,cy]=parts.map(([word,power])=>word===0n?0n:word<<BigInt(power-exponent)) as [bigint,bigint,bigint,bigint,bigint,bigint];
 return (bx-ax)*(cy-ay)===(by-ay)*(cx-ax);
}
