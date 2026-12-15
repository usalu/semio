/** 📬️ A window-local address and its issued payload retain original custody on rejection. */
import {FactoryBoxedValue,type FactoryBoxedIssuer,type FactoryBoxedPublication} from "@semio-tech/value-ts/retirement/factory/boxed";
export type WindowMutationLane="config"|"transient";
export class WindowIssuedMutation<T>{
 readonly lane:WindowMutationLane;private address:string;readonly windowKindId:string;private owner:FactoryBoxedValue<T>;
 constructor(lane:WindowMutationLane,address:string,windowKindId:string,owner:FactoryBoxedValue<T>){this.lane=lane;this.address=address;this.windowKindId=windowKindId;this.owner=owner;if(!address||!windowKindId)throw new Error("Window mutation requires its exact address");}
 static of<T>(lane:WindowMutationLane,windowId:string,windowKindId:string,value:T,issuer:FactoryBoxedIssuer<T>):WindowIssuedMutation<T>{return new WindowIssuedMutation(lane,windowId,windowKindId,new FactoryBoxedValue({value},issuer));}
 get windowId():string{return this.address;}
 originalValue():T|null{return this.owner.originalValue();}
 takeForPublication():WindowIssuedPublication<T>{const moved=this.owner.takeForPublication();return new WindowIssuedPublication(this,moved.value,moved.retirement);}
 closeStep(maximumItems:number):boolean{if(!this.owner.terminalIsEmpty()){this.owner.closeStep(maximumItems);return false;}return this.closeAddress(maximumItems);}
 closeAddress(maximumItems:number):boolean{if(this.address){if(maximumItems===0)return false;this.address="";}return true;}
 terminalIsEmpty():boolean{return this.owner.terminalIsEmpty()&&!this.address;}
 restore(retirement:FactoryBoxedPublication<T>,value:T):this{const owner=retirement.restore(value);if(owner!==this.owner)throw new Error("Window rejection changed the original issued carrier");return this;}
}
export class WindowIssuedPublication<T>{
 private original:WindowIssuedMutation<T>|null;readonly value:T;private retirement:FactoryBoxedPublication<T>;
 constructor(original:WindowIssuedMutation<T>|null,value:T,retirement:FactoryBoxedPublication<T>){this.original=original;this.value=value;this.retirement=retirement;}
 reject():WindowIssuedMutation<T>{if(!this.original)throw new Error("Window publication has already transferred its original address");const original=this.original.restore(this.retirement,this.value);this.original=null;return original;}
 closeStep(maximumItems:number):boolean{if(!this.retirement.terminalIsEmpty()){this.retirement.closeStep(maximumItems);return false;}if(this.original&&!this.original.closeAddress(maximumItems))return false;this.original=null;return true;}
 terminalIsEmpty():boolean{return this.retirement.terminalIsEmpty()&&!this.original;}
}