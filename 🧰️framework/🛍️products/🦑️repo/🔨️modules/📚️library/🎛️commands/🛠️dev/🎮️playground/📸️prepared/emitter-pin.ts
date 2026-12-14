/** 🧷️ Requires retained emitter provenance for an exact Sourcing or CAD cut. */
export function verifyExactPlaygroundEmitterPinV1(variant:string,pinned:boolean,exact:boolean):boolean{
 return pinned&&exact&&(variant==="sourcing"||variant==="cad");
}
