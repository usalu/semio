/** 🔢 Render a bounded exact coefficient-times-ten-power decimal without binary floating point. */
export function displayQuantityDecimal(value:string):string|undefined {
 if(value.length>4115)return;
 const match=/^(-?)(\d{1,4096})e(-?\d{1,16})$/.exec(value);if(!match)return;
 const sign=match[1]!,raw=match[2]!,exponent=BigInt(match[3]!);
 if(exponent>9007199254740991n||exponent< -9007199254740991n)return;
 let digits=raw.replace(/^0+/, '');if(!digits)return sign+'0';
 const trailing=/0+$/.exec(digits)?.[0].length??0;
 if(trailing)digits=digits.slice(0,-trailing);
 const power=exponent+BigInt(trailing),point=BigInt(digits.length)+power,signLength=BigInt(sign.length);
 if(power>=0n&&BigInt(digits.length)+power+signLength<=96n)return sign+digits+'0'.repeat(Number(power));
 if(power<0n&&point>0n&&BigInt(digits.length)+1n+signLength<=96n){const i=Number(point);return sign+digits.slice(0,i)+'.'+digits.slice(i);}
 if(point<=0n&&2n-point+BigInt(digits.length)+signLength<=96n)return sign+'0.'+'0'.repeat(Number(-point))+digits;
 const scientific=power+BigInt(digits.length)-1n;
 return sign+digits[0]+(digits.length>1?'.'+digits.slice(1):'')+'e'+scientific.toString();
}
