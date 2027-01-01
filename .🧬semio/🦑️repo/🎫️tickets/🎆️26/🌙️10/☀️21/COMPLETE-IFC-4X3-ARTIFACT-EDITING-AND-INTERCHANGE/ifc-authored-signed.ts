/** 🧮 Proves constant nonzero signs and exact absolute Bernstein lower bounds. */
export function signedControlBounds(derivatives:readonly bigint[],separations:readonly bigint[]){
 const bound=(values:readonly bigint[])=>{if(!values.length)throw Error("rectangle.empty");const sign=values[0]!>0n?1n:values[0]!<0n?-1n:0n;if(!sign)throw Error("rectangle.zero");let min:bigint|undefined;for(const value of values){const n=value*sign;if(n<=0n)throw Error("rectangle.fold");if(min===undefined||n<min)min=n}return{sign:Number(sign) as 1|-1,min:min!}};
 const a=bound(derivatives),b=bound(separations);return Object.freeze({derivativeSign:a.sign,separationSign:b.sign,derivativeMin:a.min,separationMin:b.min});
}
