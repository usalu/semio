import {lstatSync,readFileSync,readlinkSync,realpathSync} from "node:fs";
import {basename,dirname,isAbsolute,relative,resolve,sep} from "node:path";
import descriptorSchema from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🧬️schema/🔣️.json" with {type:"json"};
import {javascriptInstallSchemaV1} from "../../../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧱️schemas/🟦️.ts";

const stage=javascriptInstallSchemaV1.$defs.ProducerStageProtocol.const,units=Math.min("node_modules".length,descriptorSchema.definitions.RelativeBindingProtocol.const.maximumStageUnits),stageName=new RegExp("^[a-f0-9]{"+(units-1)+"}$","u"),generation=new RegExp("^[a-f0-9]{"+stage.generationPrefixUnits+"}$","u");
const targetOfV1=(dependencyRoot:string,link:string)=>{if(!isAbsolute(link)||resolve(link)!==link)return false;const part=relative(dependencyRoot,link);if(!part||isAbsolute(part)||part===".."||part.startsWith(".."+sep))return false;const pieces=part.split(sep);if(pieces[0]!==stage.rootRole||!generation.test(pieces[1]??""))return false;return pieces.length===3&&pieces[2]==="node_modules"||pieces.length===5&&pieces[2]===stage.memberDirectory&&/^(0|[1-9][0-9]*)$/u.test(pieces[3]??"")&&pieces[4]==="node_modules";};

/** 🔗️ Recognizes a retained root link to the same current workspace dependency generation. */
export function retainedRootDependencyBindingV1(workspace:string,dependencyRoot:string,root:string):boolean{
 try{const live=resolve(workspace,"node_modules"),held=resolve(root,"node_modules");if(!lstatSync(live).isSymbolicLink()||!lstatSync(held).isSymbolicLink())return false;const target=readlinkSync(held);return targetOfV1(dependencyRoot,target)&&realpathSync(held)===realpathSync(live)&&realpathSync(held)===target&&lstatSync(target).isDirectory();}catch{return false;}
}

/** 🔗️ Identifies only an owned dependency-binding exchange leaf beside an authored package. */
export function isJavascriptDependencyStageLinkV1(workspace:string,dependencyRoot:string,path:string):boolean{
 const name=basename(path);
 if(name.length!==units||name[0]!=="."||!stageName.test(name.slice(1)))return false;
 if(![workspace,dependencyRoot,path].every(value=>isAbsolute(value)&&resolve(value)===value))return false;
 const local=relative(workspace,path);if(!local||isAbsolute(local)||local===".."||local.startsWith(".."+sep))return false;
 try{const parent=dirname(path),manifest=joinPackage(parent),file=lstatSync(manifest),link=lstatSync(path),sibling=joinPackage(parent,"node_modules"),current=lstatSync(sibling);if(!file.isFile()||file.isSymbolicLink()||file.nlink!==1||file.size>1048576||!link.isSymbolicLink()||!current.isSymbolicLink())return false;const data=JSON.parse(readFileSync(manifest,"utf8"));return typeof data.name==="string"&&data.name.length>0&&targetOfV1(dependencyRoot,readlinkSync(path))&&targetOfV1(dependencyRoot,readlinkSync(sibling));}catch{return false;}
}
const joinPackage=(parent:string,name="package.json")=>resolve(parent,name);
