/** 📏 Native depth unit wire admits only proven SI prefixes and exact inch or foot factors. */
const siSymbols={
  [-18]:"am",[-15]:"fm",[-12]:"pm",[-9]:"nm",[-6]:"µm",[-3]:"mm",[-2]:"cm",[-1]:"dm",
  0:"m",1:"dam",2:"hm",3:"km",6:"Mm",9:"Gm",12:"Tm",15:"Pm",18:"Em",
} as const;
type Scale=keyof typeof siSymbols;
const conversion={
  in:{numerator:"127",denominator:"5000"},
  ft:{numerator:"381",denominator:"1250"},
} as const;
type Conversion=typeof conversion;
type NamedConversion={
  [S in keyof Conversion]:{kind:"conversion";symbol:S}&Conversion[S]
}[keyof Conversion];
export type DepthLengthUnit={kind:"si";scale10:Scale}|NamedConversion;

function plain(value:unknown):value is Record<string,unknown>{
  return typeof value==="object"&&value!==null&&Object.getPrototypeOf(value)===Object.prototype;
}

function exactKeys(value:Record<string,unknown>,keys:readonly string[]):boolean{
  return Object.keys(value).length===keys.length&&keys.every(key=>Object.hasOwn(value,key));
}

/** 🔐 Reads structured worker data without accepting aliases, floats or an unlabelled conversion. */
export function readDepthLengthUnit(value:unknown):DepthLengthUnit|undefined {
  if(!plain(value))return;
  if(value.kind==="si"&&exactKeys(value,["kind","scale10"])&&
    typeof value.scale10==="number"&&Object.hasOwn(siSymbols,value.scale10))return {kind:"si",scale10:value.scale10 as Scale};
  if(value.kind!=="conversion"||!exactKeys(value,["kind","symbol","numerator","denominator"]))return;
  if(value.symbol==="in"&&value.numerator===conversion.in.numerator&&value.denominator===conversion.in.denominator)
    return {kind:"conversion",symbol:"in",...conversion.in};
  if(value.symbol==="ft"&&value.numerator===conversion.ft.numerator&&value.denominator===conversion.ft.denominator)
    return {kind:"conversion",symbol:"ft",...conversion.ft};
}

/** 🪧 Matches the authored conversion name and the exact proved ratio before choosing a UI symbol. */
export function nativeDepthConversion(unitName:string|null,numerator:string,denominator:string):NamedConversion|undefined{
  const name=unitName?.trim().toLowerCase();
  const symbol=name==="inch"||name==="inches"||name==="in"?"in":name==="foot"||name==="feet"||name==="ft"?"ft":undefined;
  const unit=readDepthLengthUnit({kind:"conversion",symbol,numerator,denominator});
  return unit?.kind==="conversion"?unit:undefined;
}

/** 🔤 Renders a standard unit symbol with no numeric conversion of the native depth field. */
export function depthLengthSymbol(unit:DepthLengthUnit):string{
  return unit.kind==="si"?siSymbols[unit.scale10]:unit.symbol;
}
