/** 🧰 Models pair custody and paid release; no value is an authentication witness. */
export class PairCustody {
 source: {tree:object,donor:object}|null; owned: {tree:object,donor:object}|null=null; phase="unadmitted"; treeRemaining=5; donorRemaining=3; capacityRetained=0; releaseSpent=0;
 constructor(tree:object,donor:object){this.source={tree,donor};}
 commit(capacity:number):boolean {
  if(this.phase!=="unadmitted"||!this.source||capacity<8)return false;
  this.owned=this.source;this.source=null;this.capacityRetained=8;this.phase="owned";return true;
 }
 beginClose():boolean {if(this.phase!=="owned")return false;this.phase="closing";return true;}
 retire(grant:number):void {
  if(this.phase!=="closing")return;let remaining=grant;
  const tree=Math.min(remaining,this.treeRemaining);this.treeRemaining-=tree;remaining-=tree;this.releaseSpent+=tree;
  const donor=Math.min(remaining,this.donorRemaining);this.donorRemaining-=donor;remaining-=donor;this.releaseSpent+=donor;
  if(this.treeRemaining===0&&this.donorRemaining===0&&remaining>=this.capacityRetained){this.releaseSpent+=this.capacityRetained;this.capacityRetained=0;this.owned=null;this.phase="closed";}
 }
}
