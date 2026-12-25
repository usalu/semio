/** 🧰️ `RewriteRuleMutation` support shared by the leaf diff and inverse builders. */
import type {MapDelta} from "@semio-tech/framework/replication/mutation/map/schema";
import {binary64,binary64Value} from "@semio-tech/framework/value/ieee754";
import type {Rule,RuleEdge,RuleEndpoint,RuleNode,RulePort,RuleRole,LayoutPoint,RewritingArtifact} from "../../🟦️.ts";
import {emptyRewritingDiff,assignmentKey,type RewritingDiff,type RulePatch} from "../../🔺️diff/🟦️.ts";

export type MutationCode="mutation.invariant"|"mutation.target-missing"|"mutation.target-referenced"|"mutation.duplicate-id"|"mutation.no-op";
export interface MutationOutcome{status:"applied"|"no-op"|"rejected";code?:MutationCode;diff:RewritingDiff}
export type MutationFault=[MutationCode,string];
/** ✅️ An accepted change. */
export const applied=(parts:Partial<RewritingDiff>):MutationOutcome=>({status:"applied",diff:emptyRewritingDiff(parts)});
/** 🩹️ An accepted change of the rule graph. */
export const patched=(rule:RulePatch):MutationOutcome=>applied({rule});
/** 💤️ A change the base already holds. */
export const unchanged=():MutationOutcome=>({status:"no-op",code:"mutation.no-op",diff:emptyRewritingDiff()});
/** ⛔️ A refused change. */
export const refused=(code:MutationCode):MutationOutcome=>({status:"rejected",code,diff:emptyRewritingDiff()});
/** 🖋️ A map delta that sets every listed key. */
export const setEntries=<V>(rows:readonly(readonly[string,V])[]):MapDelta<V>=>({entries:Object.fromEntries(rows.map(([key,value])=>[key,{precondition:"any",operation:{kind:"set",value}}]))});
/** 🧹️ A map delta that removes every listed key. */
export const removeEntries=<V>(keys:readonly string[]):MapDelta<V>=>({entries:Object.fromEntries(keys.map(key=>[key,{precondition:"present",operation:{kind:"remove"}}]))});
/** ⚖️ Structural equality of persisted values, exact words included. */
export function same(left:unknown,right:unknown):boolean{if(left===right)return true;if(!left||!right||typeof left!=="object"||typeof right!=="object"||Array.isArray(left)!==Array.isArray(right))return false;const keys=Object.keys(left);return keys.length===Object.keys(right).length&&keys.every(key=>Object.hasOwn(right,key)&&same((left as Record<string,unknown>)[key],(right as Record<string,unknown>)[key]));}
const KEYWORDS=["OR","AND","NOT","IN","TRUE","FALSE","NULL"];
/** 🔤️ Whether `text` can name a property or parameter in the rule expression language. */
export const isIdentifier=(text:string):boolean=>/^[A-Za-z_][A-Za-z0-9_]*$/.test(text);
/** 🚫️ Whether `text` can name an element: an identifier that is no expression keyword. */
export const isVariable=(text:string):boolean=>isIdentifier(text)&&!KEYWORDS.includes(text.toUpperCase());
/** ⚪️ The node with variable `variable`. */
export const nodeOf=(rule:Rule,variable:string):RuleNode|undefined=>rule.nodes.find(node=>node.var===variable);
/** ➰️ The edge with variable `variable`. */
export const edgeOf=(rule:Rule,variable:string):RuleEdge|undefined=>rule.edges.find(edge=>edge.var===variable);
/** 🔎️ Whether a node or edge already uses `variable`. */
export const declares=(rule:Rule,variable:string):boolean=>!!(nodeOf(rule,variable)||edgeOf(rule,variable));
/** 🩻️ Whether a node record is well formed on its own. */
export const nodeHolds=(node:RuleNode):boolean=>isVariable(node.var)&&node.ports.every((port:RulePort,at)=>port.id!==""&&node.ports.findIndex(other=>other.id===port.id)===at);
/** 🕸️ The edges that start or end at node `variable`. */
export const incidentEdges=(rule:Rule,variable:string):RuleEdge[]=>rule.edges.filter(edge=>edge.source.node===variable||edge.target.node===variable);
const hasPort=(node:RuleNode,end:RuleEndpoint):boolean=>end.port===undefined||node.ports.some(port=>port.id===end.port);
const endFits:Record<RuleRole,(end:RuleNode,edge:RuleEdge)=>boolean>={preserve:end=>end.role==="preserve",delete:end=>end.role==="preserve"||end.role==="delete",create:end=>end.role==="preserve"||end.role==="create",forbid:(end,edge)=>end.role==="preserve"||end.role==="delete"||(end.role==="forbid"&&end.group===edge.group)};
/** 🤝️ Whether an edge of its role can join these two nodes. */
export const edgeRoleFits=(edge:RuleEdge,source:RuleNode,target:RuleNode):boolean=>[source,target].every(end=>endFits[edge.role](end,edge));
/** 🪫️ The refusal of an edge that would dangle or contradict the role of an end. */
export function edgeFault(rule:Rule,edge:RuleEdge):MutationFault|undefined{const source=nodeOf(rule,edge.source.node),target=nodeOf(rule,edge.target.node);if(!source||!target)return["mutation.target-missing","dangling end"];if(!hasPort(source,edge.source)||!hasPort(target,edge.target))return["mutation.target-missing","dangling port"];return edgeRoleFits(edge,source,target)?undefined:["mutation.invariant","role"];}
/** 🪤️ The refusal of a changed node that would leave one of its edges dangling or contradicting it. */
export function incidenceFault(rule:Rule,node:RuleNode):MutationFault|undefined{for(const edge of incidentEdges(rule,node.var))for(const[end,other]of[[edge.source,edge.target],[edge.target,edge.source]]as const){if(end.node!==node.var)continue;if(!hasPort(node,end))return["mutation.target-referenced","port in use"];const peer=other.node===node.var?node:nodeOf(rule,other.node);if(peer&&!edgeRoleFits(edge,node,peer))return["mutation.invariant","role"];}return undefined;}
/** 🧽️ The assignment keys of the listed variables. */
export const assignmentKeysOf=(rule:Rule,variables:readonly string[]):string[]=>rule.assignments.filter(assignment=>variables.includes(assignment.var)).map(assignment=>assignmentKey(assignment.var,assignment.property));
/** 🔁️ Expression text with every `from.property` reference renamed; strings and `$parameters` stay. */
export function renameReferences(text:string,from:string,to:string):string{const tokens=[...text.matchAll(/"(?:\\[\s\S]|[^"\\])*(?:"|$)|'[^']*(?:'|$)|[A-Za-z_][A-Za-z0-9_]*|\S/gu)];let renamed="",copied=0;for(let at=0;at+1<tokens.length;at++){const token=tokens[at]!;if(token[0]!==from||tokens[at+1]![0]!=="."||tokens[at-1]?.[0]==="$"||!isVariable(from))continue;renamed+=text.slice(copied,token.index)+to;copied=token.index+from.length;}return renamed+text.slice(copied);}
/** 📌️ Whether a condition or an assignment expression refers to `variable`. */
export const mentions=(rule:Rule,variable:string):boolean=>[...(rule.condition===undefined?[]:[rule.condition]),...(rule.groups??[]).flatMap(group=>group.condition===undefined?[]:[group.condition]),...rule.assignments.map(assignment=>assignment.expression)].some(text=>renameReferences(text,variable,"")!==text);
/** 📍️ Where the rule node `variable` sits: its layout point, else its default slot; nothing for no node. */
export function ruleGraphPosition(snapshot:RewritingArtifact,variable:string):LayoutPoint|undefined{const at=snapshot.rule.nodes.findIndex(node=>node.var===variable);if(at<0)return undefined;return snapshot.ruleLayout[variable]??{x:binary64((at%4)*220),y:binary64(Math.floor(at/4)*160)};}
/** 🟰️ Numeric equality of two layout points. */
export const samePoint=(left:LayoutPoint|undefined,right:LayoutPoint):boolean=>!!left&&binary64Value(left.x)===binary64Value(right.x)&&binary64Value(left.y)===binary64Value(right.y);
const accepts=(requirement:string,present:boolean):boolean=>requirement==="any"||requirement===(present?"present":"absent");
/** 🧮️ Applies a keyed delta after checking every precondition against the base. */
export function applyMapDelta<V>(delta:MapDelta<V>,base:Readonly<Record<string,V>>):Record<string,V>{const entries=Object.entries(delta.entries);for(const[key,entry]of entries)if(entry.operation.kind==="reject"||!accepts(entry.precondition,Object.hasOwn(base,key)))throw new Error(`mutation.apply.precondition: ${key}`);const result={...base};for(const[key,{operation}]of entries){if(operation.kind==="set")Object.defineProperty(result,key,{value:operation.value,writable:true,enumerable:true,configurable:true});else delete result[key];}return result;}
/** ↩️ The delta that restores every key the given delta touches. */
export function inverseMapDelta<V>(delta:MapDelta<V>,base:Readonly<Record<string,V>>):MapDelta<V>{return{entries:Object.fromEntries(Object.entries(delta.entries).flatMap(([key,entry]):[string,MapDelta<V>["entries"][string]][]=>{const present=Object.hasOwn(base,key);if(entry.operation.kind==="reject"||!accepts(entry.precondition,present))return[[key,{precondition:"never",operation:{kind:"reject"}}]];if(present)return[[key,{precondition:"any",operation:{kind:"set",value:base[key]!}}]];return entry.operation.kind==="set"?[[key,{precondition:"present",operation:{kind:"remove"}}]]:[];}))};}
