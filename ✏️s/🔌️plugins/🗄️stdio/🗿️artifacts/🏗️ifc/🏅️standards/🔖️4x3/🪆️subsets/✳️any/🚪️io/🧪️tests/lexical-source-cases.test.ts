import {test,expect} from 'bun:test';
import {filter} from 'lodash';
import vectors from './lexical-source-cases.json' with {type:'json'};
test('original UTF-8 lexical vectors match independent normalized-source oracle',()=>{
 for(const row of vectors.cases){const visible=filter([...Buffer.from(row.source)].map((byte,offset)=>({byte,offset})),x=>x.byte>=32&&x.byte!==127);const text=Buffer.from(visible.map(x=>x.byte)).toString('utf8');const leading=/^(?:(?: )|(?:\/\*[\s\S]*?\*\/)|(?:\\[NF]\\))*/.exec(text)![0];const rest=text.slice(leading.length);const match=/^(#[0-9]+|'(?:''|[^'])*'|[0-9]+(?:\.[0-9]*)?(?:E[+-]?[0-9]+)?)/u.exec(rest)!;const prefixBytes=Buffer.byteLength(leading),tokenBytes=Buffer.byteLength(match[0]),start=visible[prefixBytes]!.offset,end=visible[prefixBytes+tokenBytes-1]!.offset+1,kind=match[0][0]==='#'?'R':match[0][0]==="'"?'S':'N',length=kind==='R'?0:kind==='S'?Buffer.byteLength(match[0].slice(1,-1).replaceAll("''","'")):tokenBytes,id=kind==='R'?Number(match[0].slice(1)):0;expect({kind,start,end,length,id}).toEqual({kind:row.kind,start:row.start,end:row.end,length:row.length,id:row.id});}
});
