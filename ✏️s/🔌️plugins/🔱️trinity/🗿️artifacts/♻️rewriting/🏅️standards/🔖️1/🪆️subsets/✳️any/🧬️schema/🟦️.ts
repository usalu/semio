/** ♻️ Complete Rewriting state owns one role-marked rule graph and its composed Jack parent. */
import {parsePropertyValue,propertyText,type PropertyValue} from "@semio-tech/framework/graph/manifest/value";
import {type Binary64,parseBinary64} from "@semio-tech/framework/value/ieee754";
export {parsePropertyValue};export type{PropertyValue,Binary64};
import {parseJackSnapshot,type JackSnapshot} from "@semio-tech/trinity-jack/standards/1/subsets/any/schema/snapshot";
export type {JackSnapshot};
export const RULE_ROLES=["preserve","delete","create","forbid"]as const,RULE_PORT_DIRECTIONS=["in","out","undirected"]as const,PARAMETER_KINDS=["string","number","boolean"]as const,RULE_MODES=["once","all","exhaustive"]as const,RULE_DANGLINGS=["delete","refuse"]as const,RULE_PORT_ROLES=["delete","create"]as const;
export type RuleRole=typeof RULE_ROLES[number];
export type RulePortDirection=typeof RULE_PORT_DIRECTIONS[number];
export type ParameterKind=typeof PARAMETER_KINDS[number];
export type RuleMode=typeof RULE_MODES[number];
export type RuleDangling=typeof RULE_DANGLINGS[number];
export type RulePortRole=typeof RULE_PORT_ROLES[number];
export interface RulePort{id:string;kind?:string;direction?:RulePortDirection;newKind?:string;role?:RulePortRole;any?:boolean;free?:boolean}
export interface RuleNode{var:string;kind?:string;newKind?:string;role:RuleRole;group?:string;ensure:boolean;ports:RulePort[]}
export interface RuleEndpoint{node:string;port?:string}
export interface RuleEdge{var:string;kind?:string;newKind?:string;role:RuleRole;group?:string;ensure:boolean;directed:boolean;source:RuleEndpoint;target:RuleEndpoint}
export interface RuleAssignment{var:string;property:string;expression:string}
export interface ParameterSpec{name:string;kind:ParameterKind;default:PropertyValue}
export interface RuleLimits{steps:number;elements:number;matches:number}
export interface RuleStrategy{mode:RuleMode;dangling:RuleDangling;injective:boolean;limits:RuleLimits;times?:number}
export interface RuleGroup{name:string;condition?:string}
export interface Rule{nodes:RuleNode[];edges:RuleEdge[];condition?:string;groups?:RuleGroup[];assignments:RuleAssignment[];parameters:ParameterSpec[];strategy:RuleStrategy}
export interface LayoutPoint{x:Binary64;y:Binary64}
export interface RewritingArtifact{workingGraph:JackSnapshot;rule:Rule;parameterBindings:Record<string,PropertyValue>;ruleLayout:Record<string,LayoutPoint>}
function record(value:unknown,required:readonly string[]=[],optional:readonly string[]=[]):Record<string,unknown>{if(!value||typeof value!=="object"||Array.isArray(value))throw Error("rewriting object required");const row=value as Record<string,unknown>;if(required.some(key=>!Object.hasOwn(row,key))||(required.length&&Object.keys(row).some(key=>!required.includes(key)&&!optional.includes(key))))throw Error("rewriting fields differ");return row;}
function list<T>(value:unknown,parse:(value:unknown)=>T):T[]{if(!Array.isArray(value))throw Error("rewriting ordered list required");return value.map(item=>parse(item));}
function flag(value:unknown):boolean{if(typeof value!=="boolean")throw Error("rewriting boolean required");return value;}
function member<T extends string>(value:unknown,members:readonly T[]):T{if(!members.includes(value as T))throw Error("rewriting enumeration differs");return value as T;}
function identifier(value:unknown):string{const text=propertyText(value);if(!/^[A-Za-z_][A-Za-z0-9_]*$/.test(text))throw Error("rewriting identifier required");return text;}
function count(value:unknown):number{if(!Number.isInteger(value)||(value as number)<1||(value as number)>0xffffffff)throw Error("rewriting limit differs");return value as number;}
function times(value:unknown):number{if(!Number.isInteger(value)||(value as number)<0||(value as number)>0xffffffff)throw Error("rewriting times differs");return value as number;}
function optional<K extends string,T>(row:Record<string,unknown>,key:K,parse:(value:unknown)=>T):{[P in K]?:T}{return(Object.hasOwn(row,key)?{[key]:parse(row[key])}:{})as{[P in K]?:T};}
/** 🔌️ A named port of a rule node. */
export function parseRulePort(value:unknown):RulePort{const row=record(value,["id"],["kind","direction","newKind","role","any","free"]),id=propertyText(row.id);if(!id)throw Error("rewriting port id required");return{id,...optional(row,"kind",propertyText),...optional(row,"direction",item=>member(item,RULE_PORT_DIRECTIONS)),...optional(row,"newKind",propertyText),...optional(row,"role",item=>member(item,RULE_PORT_ROLES)),...optional(row,"any",flag),...optional(row,"free",flag)};}
/** ⚪️ A rule graph node keyed by its variable. */
export function parseRuleNode(value:unknown):RuleNode{const row=record(value,["var","role","ensure","ports"],["kind","newKind","group"]);return{var:identifier(row.var),...optional(row,"kind",propertyText),...optional(row,"newKind",propertyText),role:member(row.role,RULE_ROLES),...optional(row,"group",propertyText),ensure:flag(row.ensure),ports:list(row.ports,parseRulePort)};}
/** 📍️ One end of a rule edge. */
export function parseRuleEndpoint(value:unknown):RuleEndpoint{const row=record(value,["node"],["port"]);return{node:identifier(row.node),...optional(row,"port",propertyText)};}
/** ➰️ A rule graph edge keyed by its variable. */
export function parseRuleEdge(value:unknown):RuleEdge{const row=record(value,["var","role","ensure","directed","source","target"],["kind","newKind","group"]);return{var:identifier(row.var),...optional(row,"kind",propertyText),...optional(row,"newKind",propertyText),role:member(row.role,RULE_ROLES),...optional(row,"group",propertyText),ensure:flag(row.ensure),directed:flag(row.directed),source:parseRuleEndpoint(row.source),target:parseRuleEndpoint(row.target)};}
/** 🖊️ A property assignment keyed by variable and property. */
export function parseRuleAssignment(value:unknown):RuleAssignment{const row=record(value,["var","property","expression"]);return{var:identifier(row.var),property:identifier(row.property),expression:propertyText(row.expression)};}
/** 🎚️ A declared rule parameter with its typed default. */
export function parseParameterSpec(value:unknown,property:(value:unknown)=>PropertyValue=parsePropertyValue):ParameterSpec{const row=record(value,["name","kind","default"]);return{name:identifier(row.name),kind:member(row.kind,PARAMETER_KINDS),default:property(row.default)};}
/** ♟️ The application strategy of a rule. */
export function parseRuleStrategy(value:unknown):RuleStrategy{const row=record(value,["mode","dangling","injective","limits"],["times"]),limits=record(row.limits,["steps","elements","matches"]);return{mode:member(row.mode,RULE_MODES),dangling:member(row.dangling,RULE_DANGLINGS),injective:flag(row.injective),limits:{steps:count(limits.steps),elements:count(limits.elements),matches:count(limits.matches)},...optional(row,"times",times)};}
/** 🛑️ The condition of one forbidden group. */
export function parseRuleGroup(value:unknown):RuleGroup{const row=record(value,["name"],["condition"]);return{name:propertyText(row.name),...optional(row,"condition",propertyText)};}
/** 📜️ One rule graph whose elements carry a role. */
export function parseRule(value:unknown,property:(value:unknown)=>PropertyValue=parsePropertyValue):Rule{const row=record(value,["nodes","edges","assignments","parameters","strategy"],["condition","groups"]);return{nodes:list(row.nodes,parseRuleNode),edges:list(row.edges,parseRuleEdge),...optional(row,"condition",propertyText),...optional(row,"groups",item=>list(item,parseRuleGroup)),assignments:list(row.assignments,parseRuleAssignment),parameters:list(row.parameters,item=>parseParameterSpec(item,property)),strategy:parseRuleStrategy(row.strategy)};}
/** 📐️ Both coordinates retain the actual native binary64 word. */
export function parseLayoutPoint(value:unknown):LayoutPoint{const row=record(value,["x","y"]);return{x:parseBinary64(row.x),y:parseBinary64(row.y)};}
/** 🪪️ Parse the full domain parent through the actual Jack and property owners. */
export function parseRewritingArtifact(value:unknown):RewritingArtifact{const row=record(value,["workingGraph","rule","parameterBindings","ruleLayout"]);return{workingGraph:parseJackSnapshot(row.workingGraph),rule:parseRule(row.rule),parameterBindings:Object.fromEntries(Object.entries(record(row.parameterBindings)).map(([key,value])=>[propertyText(key),parsePropertyValue(value)])),ruleLayout:Object.fromEntries(Object.entries(record(row.ruleLayout)).map(([key,value])=>[propertyText(key),parseLayoutPoint(value)]))};}
