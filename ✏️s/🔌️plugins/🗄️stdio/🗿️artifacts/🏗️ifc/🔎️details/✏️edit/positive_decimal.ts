type Decimal=Readonly<{token:string;coefficient:string;exponent:number}>;
const admitted=new WeakSet<Decimal>();
/** 🔢 Admit a bounded, strictly positive IFC2x3 decimal without binary64 rounding. */
export function parsePositiveDecimal(input:string):Decimal{
 if(typeof input!=="string"||input.length<1||input.length>128)throw Error("ifc.decimal.input");
 const match=/^\+?([0-9]+)(?:\.([0-9]*))?(?:[eE]([+-]?[0-9]+))?$/.exec(input);if(!match)throw Error("ifc.decimal.input");
 const power=match[3]===undefined?0:Number(match[3]);if(!Number.isSafeInteger(power)||Math.abs(power)>4096)throw Error("ifc.decimal.range");
 let coefficient=(match[1]!+(match[2]??"")).replace(/^0+/,"");if(!coefficient)throw Error("ifc.decimal.positive");
 let exponent=power-(match[2]?.length??0);while(coefficient.endsWith("0")){coefficient=coefficient.slice(0,-1);exponent++}
 if(!Number.isSafeInteger(exponent)||Math.abs(exponent)>4096)throw Error("ifc.decimal.range");
 const value=Object.freeze({token:coefficient+".E"+exponent,coefficient,exponent});admitted.add(value);return value;
}
