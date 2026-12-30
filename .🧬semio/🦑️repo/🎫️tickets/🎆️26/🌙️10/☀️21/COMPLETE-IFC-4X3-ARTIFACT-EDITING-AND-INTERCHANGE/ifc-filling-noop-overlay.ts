export function source(input:string):string {
 const before=`  if (thickness === target.thickness) return;
  void operate("applying", async control => {`;
 const after=`  if (thickness === target.thickness) { captureSubmittedForm(current, fillingDepthForm).consumeEquivalent(); return; }
  void operate("applying", async control => {`;
 if(input.split(before).length!==2)throw Error("filling no-op anchor");
 return input.replace(before,()=>after);
}
