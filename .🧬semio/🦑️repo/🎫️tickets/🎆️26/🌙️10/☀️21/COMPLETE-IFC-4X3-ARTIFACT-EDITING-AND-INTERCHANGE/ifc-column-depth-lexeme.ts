/** 🔢 Returns a positive decimal STEP lexeme from bounded editable IFC4 column input. */
export function readColumnDepthLexeme(input:unknown):string|undefined {
  if(typeof input!=="string"||input.length>128||!/^\+?(?:\d+\.\d*|\.\d+)(?:[Ee][+-]?\d+)?(?![\s\S])/.test(input))return;
  const number=Number(input);
  if(!Number.isFinite(number)||number<=0)return;
  const value=input.replace(/^(\+?)\./,(_prefix,sign:string)=>sign+"0.");
  if(value.length<=128)return value;
}
