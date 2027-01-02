import { Buffer } from "node:buffer";

type SelectedNameStepFixtureV1 = Readonly<{entityId:number;globalId:string;originalName:string;editedName:string;before:string;after:string}>;

/** 🧱️ Confirms that exactly the selected wall Name changed in otherwise identical STEP bytes. */
export function selectedNameStepEditV1(baseline:Uint8Array,edited:Uint8Array,fixture:SelectedNameStepFixtureV1):boolean {
 const {entityId,globalId,originalName,editedName,before,after}=fixture;
 if(!Number.isSafeInteger(entityId)||entityId<1||!/^[0-3][0-9A-Za-z_$]{21}$/u.test(globalId)||
    !originalName||!editedName||originalName===editedName||/[\r\n]/u.test(originalName+editedName))return false;
 const escape=(value:string)=>value.replaceAll("'","''");
 const prefix=(name:string)=>`#${entityId}=IFCWALL('${globalId}',$,'${escape(name)}'`;
 if(before!==prefix(originalName)||after!==prefix(editedName))return false;
 const source=Buffer.from(baseline),needle=Buffer.from(before),index=source.indexOf(needle);
 if(index<0||(index>0&&source[index-1]!==10)||source.indexOf(needle,index+1)!==-1)return false;
 const records=new RegExp(`(?:^|\\n)[ \\t]*#${entityId}[ \\t]*=`,"gu");
 if([...source.toString("utf8").matchAll(records)].length!==1)return false;
 return Buffer.concat([source.subarray(0,index),Buffer.from(after),source.subarray(index+needle.length)]).equals(Buffer.from(edited));
}
