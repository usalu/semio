/** 🗂️ The taxonomy check of the gate, on the author's machine: a set that touches the taxonomy or a mutation folder is judged by the repository's own rules, with the members' texts over the tree and as it was before them, and only what the set brings is blamed. Judged: the mutation owner table (`mutationDomainOwnersProblems`, which every plug-in catalogue needs) and new mutation folders below a root the table names that it does not list (`mutationOwnerIdentity`). No compiler sees either.
 * @see ../../../../📚️library/🔍️discovery/👥️mutation-owner-rules/🟦️.ts
 * @see ../../../../📚️library/🔍️discovery/🪪️mutation-owner-identity/🟦️.ts */
import {leadingEmojiIdentity} from "../../../../../../../📦️packages/🟦️typescript/🪪️identity/🧩️grapheme/🟦️.ts";
import {foldPathEmojiIdentity} from "../../../../../../../📦️packages/🟦️typescript/🪪️identity/🛣️path/🟦️.ts";
import {mutationDomainOwnersProblems} from "../../../../📚️library/🔍️discovery/👥️mutation-owner-rules/🟦️.ts";
import {mutationDirectoryNameIsValid,mutationOwnerIdentity} from "../../../../📚️library/🔍️discovery/🪪️mutation-owner-identity/🟦️.ts";
import type {Taxonomy} from "../../../../📚️library/🔍️discovery/📑️taxonomy-document/🟦️.ts";
import type {GroupProblemV1} from "../../🟦️.ts";
import catalogue from "../📖️texts/🔣️.json";

/** 📍️ The taxonomy of the repository. */
export const GATE_TAXONOMY_V1="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json";
/** 🧾️ What the check found: problems the set brings (their path is a member), problems that were there before, and why nothing could be judged. */
export type GateTaxonomyV1=Readonly<{red:readonly GroupProblemV1[];elsewhere:readonly GroupProblemV1[];unread?:string}>;
/** 🌳️ The set as the check sees it: texts with the members over the tree, the text of a member before its edit (`undefined`: unknown), and the files the tree has below a folder. */
export type GateTaxonomyPortsV1=Readonly<{read(path:string):string|null;previous(path:string):string|null|undefined;files(folder:string):readonly string[]}>;

const MUTATIONS="/🧬️mutations/";

/** 🚪️ Whether a set concerns the check at all: it holds the taxonomy or a file below a mutation folder. */
export const gateTaxonomyConcernsV1=(members:readonly string[]):boolean=>members.some(path=>path===GATE_TAXONOMY_V1||path.includes(MUTATIONS));

const said=(key:"taxonomyEmoji"|"taxonomyUnlisted"|"taxonomyRule",values:Readonly<Record<string,string>>):string=>(["en","de"] as const).map(language=>catalogue.messages[key][language].replace(/\{(\w+)\}/gu,(_,name:string)=>values[name]??"")).join(" / ");
const identityOf=(name:string):string=>foldPathEmojiIdentity(leadingEmojiIdentity(name).first);
const twin=(name:string,siblings:readonly string[]):string|undefined=>siblings.find(other=>other!==name&&identityOf(other)===identityOf(name));
const short=(path:string):string=>{const at=path.lastIndexOf(MUTATIONS),artifact=/🗿️artifacts\/([^/]+)/u.exec(path)?.[1];return at<0?path:`${artifact===undefined?"":artifact+" "}${path.slice(at+MUTATIONS.length)}`;};

const tableProblems=(taxonomy:Taxonomy):ReadonlyMap<string,Readonly<{path:string;reason:string}>>=>new Map(mutationDomainOwnersProblems(taxonomy.mutationDomainOwners,taxonomy.pathEmojiPolicy.genericEmojiIdentities).map(problem=>{
 const emoji=/^(.*) violates mutation-domain duplicate emoji identity\.$/u.exec(problem),path=emoji?.[1]??"",at=path.indexOf(MUTATIONS),root=path.slice(0,at+MUTATIONS.length-1),parts=path.slice(at+MUTATIONS.length).split("/"),domains=taxonomy.mutationDomainOwners?.[root];
 const neighbour=emoji&&at>=0&&domains?twin(parts.at(-1)!,Object.keys(parts.length===1?domains:domains[parts[0]!]??{})):undefined;
 return [problem,neighbour===undefined?{path:"",reason:said("taxonomyRule",{problem})}:{path,reason:said("taxonomyEmoji",{path:short(path),neighbour})}] as const;
}));

/** 🧪️ Judges a set; a taxonomy that cannot be read, as it is or as it was, judges nothing. */
export function gateTaxonomyV1(members:readonly string[],ports:GateTaxonomyPortsV1):GateTaxonomyV1{
 const changed=members.includes(GATE_TAXONOMY_V1),earlier=changed?ports.previous(GATE_TAXONOMY_V1):undefined;
 let after:Taxonomy,before:Taxonomy,now:ReturnType<typeof tableProblems>,was:ReturnType<typeof tableProblems>;
 try{
  const text=ports.read(GATE_TAXONOMY_V1);
  if(text===null)throw Error(`${GATE_TAXONOMY_V1} is missing`);
  after=JSON.parse(text) as Taxonomy;
  before=typeof earlier==="string"?JSON.parse(earlier) as Taxonomy:after;
  now=tableProblems(after);
  was=before===after?now:tableProblems(before);
 }catch(error){return {red:[],elsewhere:[],unread:String((error as Error)?.message??error).slice(0,200)};}
 const blamed=(folder:string):string=>changed?GATE_TAXONOMY_V1:members.find(path=>folder===""||path.startsWith(folder+"/"))??members.find(path=>path.includes(MUTATIONS))??members[0]!;
 const red:GroupProblemV1[]=[],elsewhere:GroupProblemV1[]=[];
 for(const[problem,row]of now){
  if(was.has(problem))elsewhere.push({path:row.path||GATE_TAXONOMY_V1+"#"+elsewhere.length,reason:row.reason});
  else red.push({path:blamed(row.path),reason:row.reason});
 }
 const existed=(folder:string):boolean=>ports.files(folder).some(path=>!members.includes(path))||members.some(path=>path.startsWith(folder+"/")&&ports.previous(path)!==null),seen=new Set<string>();
 for(const root of Object.keys(after.mutationDomainOwners??{}))for(const member of members){
  if(!member.startsWith(root+"/")||ports.read(member)===null)continue;
  const[domain,operation,leaf]=member.slice(root.length+1).split("/"),listed=after.mutationDomainOwners[root]![domain!];
  const owner=listed?leaf===undefined?undefined:`${domain}/${operation}`:operation===undefined?undefined:mutationDirectoryNameIsValid(domain!,after)&&(after.mutationBehaviorFacetDirs??[]).includes(operation)?domain:leaf===undefined?undefined:`${domain}/${operation}`;
  if(owner===undefined||seen.has(root+"/"+owner))continue;
  seen.add(root+"/"+owner);
  const name=owner.slice(owner.lastIndexOf("/")+1),folder=`${root}/${owner}`;
  if(!mutationDirectoryNameIsValid(name,after)||mutationOwnerIdentity(root,owner,after)!==null||existed(folder))continue;
  red.push({path:member,reason:said("taxonomyUnlisted",{path:short(folder)})});
  const neighbour=twin(name,Object.keys(listed??after.mutationDomainOwners[root]!));
  if(neighbour!==undefined)red.push({path:member,reason:said("taxonomyEmoji",{path:short(folder),neighbour})});
 }
 return {red,elsewhere};
}

