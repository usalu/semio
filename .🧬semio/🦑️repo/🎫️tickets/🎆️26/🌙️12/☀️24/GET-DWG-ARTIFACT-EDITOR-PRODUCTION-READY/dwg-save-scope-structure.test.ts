import {expect,test} from "bun:test";
import {parse} from "@babel/parser";
import ts from "typescript";
import {resolve} from "node:path";
import proof from "./dwg-save-scope-structure.json" with {type:"json"};

type Entry = {owners:readonly string[]; name:string; at:number};

/** 🧬️ Reads call sites under named declarations using the TypeScript parser. */
function typescriptCalls(source:string): Entry[] {
  const tree=ts.createSourceFile("scope.tsx",source,ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  const calls:Entry[]=[];
  function walk(node:ts.Node,owners:readonly string[]) {
    const binding=(ts.isVariableDeclaration(node)||ts.isPropertyAssignment(node)) && node.name;
    const next=binding&&ts.isIdentifier(binding)?[...owners,binding.text]:owners;
    if(ts.isCallExpression(node)&&ts.isIdentifier(node.expression))
      calls.push({owners:next,name:node.expression.text,at:node.getStart()});
    ts.forEachChild(node,child=>walk(child,next));
  }
  walk(tree,[]);
  return calls;
}

/** 🌿️ Reads the same ordered call sites with Babel's independent parser. */
function babelCalls(source:string): Entry[] {
  const tree=parse(source,{sourceType:"module",plugins:["typescript","jsx"]});
  const calls:Entry[]=[];
  function walk(node:any,owners:readonly string[]) {
    if(!node||typeof node!=="object")return;
    if(Array.isArray(node)){for(const child of node)walk(child,owners);return;}
    const binding=node.type==="VariableDeclarator"?node.id:node.type==="ObjectProperty"?node.key:undefined;
    const next=binding?.type==="Identifier"?[...owners,binding.name]:owners;
    if(node.type==="CallExpression"&&node.callee?.type==="Identifier")
      calls.push({owners:next,name:node.callee.name,at:node.start});
    for(const child of Object.values(node))walk(child,next);
  }
  walk(tree,[]);
  return calls;
}

/** 🪪️ Selects only the ordered calls of one archive ownership boundary. */
function orderedCallNames(entries: Entry[],scope: typeof proof.paths[number]): string[] {
  return entries.filter(call=>{
    if(!scope.calls.includes(call.name))return false;
    let at=-1;
    return scope.owner.every(name=>{
      at=call.owners.indexOf(name,at+1);
      return at!==-1;
    });
  }).sort((a,b)=>a.at-b.at).map(call=>call.name);
}

const root=process.env.SEMIO_DWG_SAVE_PROOF_ROOT||".";
const source=await Bun.file(resolve(root,proof.scope)).text();
const authored=typescriptCalls(source),independent=babelCalls(source);
for(const line of proof.paths)test(line.owner.join(" / ")+" keeps the ordered Original Save calls",()=>{
  expect(orderedCallNames(authored,line)).toEqual(orderedCallNames(independent,line));
  expect(orderedCallNames(authored,line)).toEqual(line.calls);
});
