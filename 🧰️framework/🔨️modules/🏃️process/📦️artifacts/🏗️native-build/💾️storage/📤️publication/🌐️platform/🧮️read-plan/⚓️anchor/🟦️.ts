/** 🔒️ Accepts the same directory or its exact write-bit removal at a staged root. */
export function acceptsProtectedRootAnchorV1(expected:string|undefined,actual:string,root:boolean):boolean{
 if(expected===actual)return true;
 if(!root||expected===undefined)return false;
 const before=expected.split(":"),after=actual.split(":");
 if(before.length!==3||after.length!==3||before[0]!==after[0]||before[1]!==after[1]||!/^\d+$/u.test(before[2]!)||!/^\d+$/u.test(after[2]!))return false;
 return BigInt(after[2]!)===(BigInt(before[2]!)&~0o222n);
}
