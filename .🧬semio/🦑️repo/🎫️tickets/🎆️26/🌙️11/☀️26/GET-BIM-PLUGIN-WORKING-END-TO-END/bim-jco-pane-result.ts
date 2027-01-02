/** 🪟 Validates and copies the optional JCO pane-render variant before Worker transport. */
export function normalizePaneRenderOutcomeV1(raw: unknown, activationGeneration: bigint, encodeReceipt: (receipt: any) => Uint8Array): unknown {
  const maxU64=0xffffffffffffffffn,maxSafe=BigInt(Number.MAX_SAFE_INTEGER);
  const exact=(value:any,keys:string[])=>{
    if(!value||typeof value!=="object"||Array.isArray(value)||Object.keys(value).length!==keys.length||keys.some(key=>!Object.hasOwn(value,key)))throw Error("pane-render-outcome.invalid-shape");
    return value;
  };
  const positive=(value:any,max:bigint)=>typeof value==="bigint"&&value>0n&&value<=max;
  const text=(value:any)=>typeof value==="string"&&value.length>0&&new TextEncoder().encode(value).length<=256&&!/[\u0000-\u001f\u007f]/u.test(value);
  const lifetime=(value:any)=>{
    const x=exact(value,["activationGeneration","instanceId","guestLifetime"]);
    if(!positive(x.activationGeneration,maxU64)||x.activationGeneration!==activationGeneration||!Number.isInteger(x.instanceId)||x.instanceId<0||x.instanceId>0xffffffff||!positive(x.guestLifetime,maxU64))throw Error("pane-render-outcome.invalid-lifetime");
    return {activationGeneration:x.activationGeneration,instanceId:x.instanceId,guestLifetime:x.guestLifetime};
  };
  const same=(a:any,b:any)=>a.activationGeneration===b.activationGeneration&&a.instanceId===b.instanceId&&a.guestLifetime===b.guestLifetime;
  const request=(value:any)=>{
    const x=exact(value,["lifetime","transitionSequence","paneEpoch","refreshId","windowId","windowKindId"]),life=lifetime(x.lifetime);
    if(!positive(x.transitionSequence,maxSafe)||!positive(x.paneEpoch,maxSafe)||!positive(x.refreshId,maxSafe)||!text(x.windowId)||!text(x.windowKindId))throw Error("pane-render-outcome.invalid-request");
    return {lifetime:life,transitionSequence:x.transitionSequence,paneEpoch:x.paneEpoch,refreshId:x.refreshId,windowId:x.windowId,windowKindId:x.windowKindId};
  };
  if(raw===undefined||raw===null)return undefined;
  let value:any=raw;
  if(value?.tag==="none"){exact(value,["tag"]);return undefined}
  if(value?.tag==="some")value=exact(value,["tag","val"]).val;
  const variant=exact(value,["tag","val"]);
  if(variant.tag==="pending"||variant.tag==="rejected")return {tag:variant.tag,val:request(variant.val)};
  if(variant.tag!=="refreshed"&&variant.tag!=="unchanged")throw Error("pane-render-outcome.invalid-tag");
  const x=exact(variant.val,["request","surface","revision","patchReceipt"]),issued=request(x.request);
  const surface=exact(x.surface,["instance","surface"]),patch=exact(x.patchReceipt,["lifetime","patchSequence"]),patchLife=lifetime(patch.lifetime);
  if(surface.instance!==issued.lifetime.instanceId||surface.surface!==issued.windowId||!positive(x.revision,maxSafe)||!same(patchLife,issued.lifetime)||!positive(patch.patchSequence,maxU64))throw Error("pane-render-outcome.invalid-receipt");
  const patchReceipt={lifetime:patchLife,patchSequence:patch.patchSequence};
  encodeReceipt(patchReceipt);
  return {tag:variant.tag,val:{request:issued,surface:{instance:surface.instance,surface:surface.surface},revision:x.revision,patchReceipt}};
}
