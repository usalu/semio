import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
import {plugin} from "bun";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),proofPath=resolve(root,"🔎️details/✏️edit/identifier_fork_2x3.ts"),ownerPath=resolve(root,"🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts");
const one=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("multi-member owner anchor "+a);return s.replace(a,()=>b)};
export function multiMemberOwnerUpdates(){
 let proof=readFileSync(proofPath,"utf8"),owner=readFileSync(ownerPath,"utf8");
 for(const [s,h]of [[proof,"74e4967cc062ae1610137cbefff05a019ff8d81c23911ae0b35272b8e3e389e4"],[owner,"946880ceb74bf3f4fbb1642eb44579c6d92ba58c5ed6f0e694f8de10c7888100"]])if(createHash("sha256").update(s).digest("hex")!==h)throw Error("multi-member owner preimage");
 proof=one(proof,'if(members.length!==1||members[0]!==target.property)throw Error("ifc.fork.members");','if(members.length>4096||!members.includes(target.property))throw Error("ifc.fork.members");for(const id of members){if(!catalog.ifc2x3IsSubtype(one(id).typeName,"IFCPROPERTY"))throw Error("ifc.fork.members");const pending=tick();if(pending)await pending;}');
 proof=one(proof,'return{before:nominal.values[0].value,propertyIndex,setIndex,newProperty:maxId+1n};','return{before:nominal.values[0].value,propertyIndex,setIndex,newProperty:maxId+1n,membersBefore:members};');
 owner=one(owner,'newProperty:bigint;setIndex:number;propertyIndex:number;original:ForkInstance','newProperty:bigint;membersBefore:readonly bigint[];setIndex:number;propertyIndex:number;original:ForkInstance');
 owner=one(owner,'newProperty?:bigint;direction:"set"|"undo"|"redo";before:string;after:string;unchanged?:true','newProperty?:bigint;membersBefore:readonly bigint[];direction:"set"|"undo"|"redo";before:string;after:string;unchanged?:true');
 owner=one(owner,'before:proof.before,after:text.value,direction:"set" as const,unchanged:true as const','before:proof.before,after:text.value,membersBefore:Object.freeze([...proof.membersBefore]),direction:"set" as const,unchanged:true as const');
 owner=one(owner,'newProperty:nextId,setIndex:proof.setIndex','newProperty:nextId,membersBefore:Object.freeze([...proof.membersBefore]),setIndex:proof.setIndex');
 owner=one(owner,'newProperty:event.newProperty,before:event.before,after:event.after,direction:"set" as const','newProperty:event.newProperty,before:event.before,after:event.after,membersBefore:event.membersBefore,direction:"set" as const');
 owner=one(owner,'const members=set.entities[0].arguments[4];if(members?.kind!=="list"||members.values.length!==1||members.values[0]?.kind!=="ref"||members.values[0].value!==(undo?event.newProperty:event.property))throw Error("ifc.fork.stale");','const members=set.entities[0].arguments[4],afterMembers=event.membersBefore.map(id=>id===event.property?event.newProperty:id),expected=undo?afterMembers:event.membersBefore;if(members?.kind!=="list"||members.values.length!==expected.length||members.values.some((value,index)=>value.kind!=="ref"||value.value!==expected[index]))throw Error("ifc.fork.stale");');
 owner=one(owner,'args[4]={kind:"list",values:[{kind:"ref",value:undo?event.property:event.newProperty}]};','args[4]={kind:"list",values:(undo?event.membersBefore:afterMembers).map(value=>({kind:"ref" as const,value}))};');
 owner=one(owner,'newProperty:event.newProperty,before:event.before,after:event.after,direction}}','newProperty:event.newProperty,before:event.before,after:event.after,membersBefore:event.membersBefore,direction}}');
 return new Map([[proofPath,proof],[ownerPath,owner]]);
}
export function register(){const updates=multiMemberOwnerUpdates();plugin({name:"multimember-owner",setup(build){for(const [path,contents]of updates){const filter=new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");build.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(path)}))}}})}
