import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
import {plugin} from "bun";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),proofPath=resolve(root,"🔎️details/✏️edit/private_label.ts"),ownerPath=resolve(root,"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts");
const one=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("IFC4 Identifier anchor "+a);return s.replace(a,()=>b)};
export function ifc4IdentifierUpdates(){
 let proof=readFileSync(proofPath,"utf8"),owner=readFileSync(ownerPath,"utf8");
 for(const [s,h]of [[proof,"45bd6bf60f0fd2b659adb20510af984a758d643c1e86faa912cbac92e648b228"],[owner,"a6ca00a5daba71b4a6f66ee6d039faac55658378d00ce0abd0822794e9650efd"]])if(createHash("sha256").update(s).digest("hex")!==h)throw Error("IFC4 Identifier preimage");
 proof=one(proof,'domain.width!==(expected==="IFCLABEL"?(graph.standard==="IFC4"?255:null):null)','domain.width!==((expected==="IFCLABEL"||expected==="IFCIDENTIFIER")&&graph.standard==="IFC4"?255:null)');
 proof=one(proof,'expected==="IFCIDENTIFIER"&&(graph.standard!=="IFC2X3"||!graph.values.unset?.(property.args[slot(property,"Unit","IFCUNIT")]))','expected==="IFCIDENTIFIER"&&!graph.values.unset?.(property.args[slot(property,"Unit","IFCUNIT")])');
 proof=one(proof,'if(expected==="IFCLABEL")validateLabelPayload({value:text},graph.standard);','if(expected==="IFCLABEL"||expected==="IFCIDENTIFIER"&&graph.standard==="IFC4")validateLabelPayload({value:text},graph.standard);');
 owner=one(owner,'expected==="IFCPOSITIVELENGTHMEASURE"||expected==="IFCCOUNTMEASURE"||expected==="IFCIDENTIFIER"','expected==="IFCPOSITIVELENGTHMEASURE"||expected==="IFCCOUNTMEASURE"');
 owner=one(owner,'value.kind==="positive-length"||value.kind==="count"||value.kind==="identifier"','value.kind==="positive-length"||value.kind==="count"');
 owner=one(owner,'value.kind==="text"?"IFCTEXT":value.kind==="real"','value.kind==="text"?"IFCTEXT":value.kind==="identifier"?"IFCIDENTIFIER":value.kind==="real"');
 owner=one(owner,'if(value.kind==="real"&&proof.value.kind==="real"&&Object.is(Number(value.value),Number(proof.value.value)))','if(value.kind==="identifier")validateLabelPayload({value:value.value},"IFC4");if(value.kind==="identifier"&&proof.value.kind==="identifier"&&value.value===proof.value.value||value.kind==="real"&&proof.value.kind==="real"&&Object.is(Number(value.value),Number(proof.value.value)))');
 owner=one(owner,'expected.kind==="text"?"IFCTEXT":expected.kind==="real"','expected.kind==="text"?"IFCTEXT":expected.kind==="identifier"?"IFCIDENTIFIER":expected.kind==="real"');
 owner=one(owner,'expected.kind==="text"?item?.kind!=="string"||item.value!==expected.value:','expected.kind==="text"||expected.kind==="identifier"?item?.kind!=="string"||item.value!==expected.value:');
 owner=one(owner,'next.kind==="text"?{kind:"typedValue",value:{name:"IFCTEXT",items:[{kind:"string",value:next.value}]}}:','next.kind==="text"||next.kind==="identifier"?{kind:"typedValue",value:{name:next.kind==="text"?"IFCTEXT":"IFCIDENTIFIER",items:[{kind:"string",value:next.value}]}}:');
 return new Map([[proofPath,proof],[ownerPath,owner]]);
}
export function register(){const updates=ifc4IdentifierUpdates();plugin({name:"ifc4-private-identifier",setup(build){for(const [path,contents]of updates){const filter=new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");build.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(path)}))}}})}
