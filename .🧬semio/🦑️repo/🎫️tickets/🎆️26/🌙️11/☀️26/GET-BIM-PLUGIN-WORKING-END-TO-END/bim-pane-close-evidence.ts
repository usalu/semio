import { paneWireText, paneWireTarget } from "../🛤️poll-lanes/pane-wire-text.ts";

type Life=Readonly<{activationGeneration:bigint;instanceId:number;guestLifetime:bigint}>;
type Mount=Readonly<{session:string;sequence:number;type:"mount"|"close";windowId:string;kind:string;incarnation:string}>;
export type PaneCloseEvidenceFact=Readonly<{lifetime:Life;transitionSequence:bigint;paneEpoch:bigint;windowId:string;windowKindId:string;kind:"retired"}>;
const MAX_U64=0xffffffffffffffffn;
const shape=(v:unknown,keys:readonly string[]):v is Record<string,any>=>!!v&&typeof v==="object"&&!Array.isArray(v)&&Object.keys(v).length===keys.length&&keys.every(k=>Object.hasOwn(v,k));
const object=(v:unknown):v is object=>!!v&&typeof v==="object"&&!Array.isArray(v);
const lifeValid=(v:unknown):v is Life=>shape(v,["activationGeneration","instanceId","guestLifetime"])&&typeof v.activationGeneration==="bigint"&&v.activationGeneration>0n&&v.activationGeneration<=MAX_U64&&Number.isInteger(v.instanceId)&&v.instanceId>=0&&v.instanceId<=0xffffffff&&typeof v.guestLifetime==="bigint"&&v.guestLifetime>0n&&v.guestLifetime<=MAX_U64;
const mountValid=(v:unknown):v is Mount=>shape(v,["session","sequence","type","windowId","kind","incarnation"])&&paneWireText(v.session,128)&&Number.isSafeInteger(v.sequence)&&v.sequence>0&&(v.type==="mount"||v.type==="close")&&paneWireTarget(v.windowId,256)&&paneWireTarget(v.kind,256)&&paneWireText(v.incarnation,128);
const sameFact=(v:unknown,f:PaneCloseEvidenceFact):boolean=>shape(v,["lifetime","transitionSequence","paneEpoch","windowId","windowKindId","kind"])&&lifeValid(v.lifetime)&&v.lifetime.activationGeneration===f.lifetime.activationGeneration&&v.lifetime.instanceId===f.lifetime.instanceId&&v.lifetime.guestLifetime===f.lifetime.guestLifetime&&v.transitionSequence===f.transitionSequence&&v.paneEpoch===f.paneEpoch&&v.windowId===f.windowId&&v.windowKindId===f.windowKindId&&v.kind===f.kind;

/** 🧾 Seals exact terminal and subsequent census evidence from independently bound Worker ports. */
export class PaneCloseEvidence {
 readonly fact:PaneCloseEvidenceFact;
 private terminalSeal:object|null=null;
 private censusSeal:object|null=null;
 private rejected=false;
 private consumed=false;
 private closed=false;
 constructor(private readonly child:object,mount:Mount,close:Mount,lifetime:Life,private readonly current:()=>void,private readonly terminalAuthority:object,private readonly censusAuthority:object,private readonly control:object,private readonly censusCurrent:()=>void){
  if(!object(child)||!object(terminalAuthority)||!object(censusAuthority)||!object(control)||terminalAuthority===censusAuthority||terminalAuthority===control||censusAuthority===control||typeof current!=="function"||typeof censusCurrent!=="function"||!lifeValid(lifetime)||!mountValid(mount)||!mountValid(close)||mount.type!=="mount"||close.type!=="close"||mount.sequence>=Number.MAX_SAFE_INTEGER||close.sequence!==mount.sequence+1||mount.session!==close.session||mount.windowId!==close.windowId||mount.kind!==close.kind||mount.incarnation!==close.incarnation)throw Error("pane-close-evidence-invalid-owner");
  this.fact=Object.freeze({lifetime:Object.freeze({...lifetime}),transitionSequence:BigInt(close.sequence),paneEpoch:BigInt(mount.sequence),windowId:mount.windowId,windowKindId:mount.kind,kind:"retired"});
  current();
 }
 recordTerminal(child:object,authority:object,control:object,raw:unknown):object|null {
  if(this.closed||this.consumed||this.rejected||child!==this.child||authority!==this.terminalAuthority||control!==this.control)return null;
  this.ownerCurrent();
  if(!shape(raw,["input","outcome"])||!sameFact(raw.input,this.fact))return null;
  if(raw.outcome==="rejected"){this.rejected=true;return null}
  if(raw.outcome!=="applied")return null;
  return this.terminalSeal??=Object.freeze({});
 }
 recordCensus(child:object,authority:object,control:object,terminalSeal:object,raw:unknown):object|null {
  if(this.closed||this.consumed||this.rejected||child!==this.child||authority!==this.censusAuthority||control!==this.control||!this.terminalSeal||terminalSeal!==this.terminalSeal)return null;
  this.ownerCurrent();
  if(!shape(raw,["input","state"])||raw.state!=="drained"||!sameFact(raw.input,this.fact))return null;
  this.assertCensusCurrent();
  return this.censusSeal??=Object.freeze({});
 }
 consume(child:object,proof:object):boolean {
  if(this.closed||this.consumed||this.rejected||child!==this.child||!this.censusSeal||proof!==this.censusSeal)return false;
  this.ownerCurrent();this.assertCensusCurrent();this.consumed=true;return true;
 }
 private ownerCurrent():void {try{this.current()}catch(error){this.closed=true;throw error}}
 private assertCensusCurrent():void {try{this.censusCurrent()}catch(error){this.closed=true;throw error}}
 close():void {this.closed=true}
}
