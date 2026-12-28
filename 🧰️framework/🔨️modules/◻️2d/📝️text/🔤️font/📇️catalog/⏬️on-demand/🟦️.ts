/** ⏬️ Fonts too large to ship with the start of the app: fetched when a text needs a character only they cover. */
import declaration from "./🔣️.json";

export type OnDemandFont=Readonly<{family:string;file:string;byteSize:number;root:string;licence:string;coverage:readonly (readonly number[])[]}>;
/** 🪜️ The order in which on-demand fonts stand behind the bundled fallbacks, the same for everyone; `root` and `byteSize` address the file in the blob store. */
export const ON_DEMAND_FONTS:readonly OnDemandFont[]=declaration.fonts;
export type OnDemandState="absent"|"loading"|"ready"|"offline"|"changed";
export type OnDemandNotice=Readonly<{family:string;key:"font.on-demand-loading"|"font.on-demand-offline"|"font.on-demand-changed"}>;

/** 🔎️ Whether the font maps `scalar`. */
export function onDemandCovers(font:OnDemandFont,scalar:number):boolean{
  let low=0,high=font.coverage.length;
  while(low<high){const middle=(low+high)>>1,[first,last]=font.coverage[middle]!;if(scalar<first!)high=middle;else if(scalar>last!)low=middle+1;else return true;}
  return false;
}
/** 🧮️ The fonts that carry the characters the bundled fonts lack, in declared order. */
export function neededOnDemandFonts(missing:readonly string[]):OnDemandFont[]{
  const needed=new Set<OnDemandFont>();
  for(const character of missing){const font=ON_DEMAND_FONTS.find(font=>onDemandCovers(font,character.codePointAt(0)!));if(font)needed.add(font);}
  return ON_DEMAND_FONTS.filter(font=>needed.has(font));
}
/** 🚦️ What a host knows about each on-demand font: it fetches what `want` returns and reports how that ended. */
export class OnDemandFonts{
  private readonly states=new Map<string,OnDemandState>();
  state(family:string):OnDemandState{return this.states.get(family)??"absent";}
  want(missing:readonly string[]):OnDemandFont[]{
    const fetch=neededOnDemandFonts(missing).filter(font=>this.state(font.family)==="absent");
    for(const font of fetch)this.states.set(font.family,"loading");
    return fetch;
  }
  arrived(family:string,byteSize:number,root:string):OnDemandState{
    const font=ON_DEMAND_FONTS.find(font=>font.family===family);
    if(!font||this.state(family)!=="loading")return this.state(family);
    this.states.set(family,font.byteSize===byteSize&&font.root===root?"ready":"changed");
    return this.state(family);
  }
  unreachable(family:string):void{if(this.state(family)==="loading")this.states.set(family,"offline");}
  retry():void{for(const[family,state]of this.states)if(state==="offline"||state==="changed")this.states.delete(family);}
  exportWaits(missing:readonly string[]):boolean{return neededOnDemandFonts(missing).some(font=>this.state(font.family)==="absent"||this.state(font.family)==="loading");}
  notices(missing:readonly string[]):OnDemandNotice[]{
    return neededOnDemandFonts(missing).flatMap(({family}):OnDemandNotice[]=>{const state=this.state(family);return state==="ready"||state==="absent"?[]:[{family,key:`font.on-demand-${state}`}];});
  }
}
