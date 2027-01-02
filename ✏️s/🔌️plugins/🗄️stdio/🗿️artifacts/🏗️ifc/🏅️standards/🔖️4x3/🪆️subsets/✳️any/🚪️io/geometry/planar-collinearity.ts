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

/** 🧮 Tests collinearity in the authored binary64 coordinates without a rounding tolerance. */
export function ifcPlanarCollinear(first:PlanarPoint,middle:PlanarPoint,last:PlanarPoint):boolean {
 return collinearCoordinates(first[0],first[1],middle[0],middle[1],last[0],last[1]);
}

type SpatialPoint=readonly [number,number,number];
const transverseAxes=[[1,2],[0,2],[0,1]] as const;

/** 📏 Tests both projections that share a varying spatial coordinate. */
export function ifcSpatialCollinear(first:SpatialPoint,middle:SpatialPoint,last:SpatialPoint,axis:0|1|2):boolean {
 const [a,b]=transverseAxes[axis],start=first[axis],mid=middle[axis],end=last[axis];
 return start!==end && collinearCoordinates(start,first[a],mid,middle[a],end,last[a])
  && collinearCoordinates(start,first[b],mid,middle[b],end,last[b]);
}

/** 🧮 Bounds integer coordinates so both determinant products stay exactly within binary64 precision. */
function smallExactInteger(coordinate:number):boolean {
 return Number.isInteger(coordinate)&&Math.abs(coordinate)<=2**25;
}

function collinearCoordinates(firstX:number,firstY:number,middleX:number,middleY:number,lastX:number,lastY:number):boolean {
 if(firstX===lastX)return middleX===firstX;
 if(firstY===lastY)return middleY===firstY;
 const coordinates=[firstX,firstY,middleX,middleY,lastX,lastY];
 if(coordinates.every(smallExactInteger)){
  return (middleX-firstX)*(lastY-firstY)===(middleY-firstY)*(lastX-firstX);
 }
 const parts=coordinates.map(coordinateWord);
 const exponent=Math.min(...parts.filter(([word])=>word!==0n).map(([,power])=>power));
 const [ax,ay,bx,by,cx,cy]=parts.map(([word,power])=>word===0n?0n:word<<BigInt(power-exponent)) as [bigint,bigint,bigint,bigint,bigint,bigint];
 return (bx-ax)*(cy-ay)===(by-ay)*(cx-ax);
}
