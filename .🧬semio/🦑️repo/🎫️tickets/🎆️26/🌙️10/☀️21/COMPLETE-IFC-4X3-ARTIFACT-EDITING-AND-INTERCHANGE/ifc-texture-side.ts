/** 🌓 Resolves authored texture sides and the mesh producer's uniform corner winding. */
export type TextureSide="positive"|"negative";
type Point=readonly number[];

/** 📐 The viewport's two projected axes cross toward increasing painter depth. */
export function textureFaceVisible(side:TextureSide|undefined,a:Point,b:Point,c:Point):boolean{
 if(side===undefined)return true;
 const u=(b[0]!-a[0]!)*(c[1]!-a[1]!),v=(b[1]!-a[1]!)*(c[0]!-a[0]!);
 const turn=u-v,uncertainty=8*Number.EPSILON*(Math.abs(u)+Math.abs(v));
 return Number.isFinite(turn)&&(side==="positive"?turn>uncertainty:turn< -uncertainty);
}

/** 🔃 Accepts authored order or the existing geometry producer's reflected corner swap. */
export function textureCornerWinding(source:readonly number[],mesh:readonly number[],at:number):number{
 if(at<0||at+2>=source.length||at+2>=mesh.length||source[at]!==mesh[at])return 0;
 const a=source[at+1],b=source[at+2],x=mesh[at+1],y=mesh[at+2];
 return (a===x&&b===y?1:0)|(a===y&&b===x?2:0);
}
