import {test,expect} from "bun:test";
import cases from "./xlsx-numeric-batch-proposed-cases-dec13.json";

test("proposed numeric batch admission is all-or-none",()=>{
 for(const row of cases.cases){
  const staged=new Map(row.initial.map(cell=>[cell.row+":"+cell.column,{...cell}])),seen=new Set<string>();let valid=row.revisionMatches;
  for(const edit of row.edits){const key=edit.row+":"+edit.column,old=staged.get(key),number=/^[+-]?(?:(?:[0-9]+(?:\.[0-9]*)?)|(?:\.[0-9]+))(?:[eE][+-]?[0-9]+)?$/.test(edit.lexeme)&&Number.isFinite(Number(edit.lexeme));
   if(seen.has(key)||edit.row<1||edit.row>1048576||edit.column<0||edit.column>=16384||!number||old?.kind!=="number"){valid=false;break;}seen.add(key);staged.set(key,{...old,lexeme:edit.lexeme});
  }
  expect(!valid?"refused":row.edits.length?"applied":"noop",row.name).toBe(row.expected);
 }
});
