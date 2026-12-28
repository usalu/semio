/** 🧭️ One font file from the author's disk to a second participant's outlines: intake, chunks, transfer, list, use. */
import {expect,test} from "bun:test";
import opentype from "opentype.js";
import law from "./🧫️fixtures/🔣️.json";
import {FontIntake,fontEntries,resolveTextFont} from "../../🟦️.ts";
import {byteChunks,ByteTreeJob} from "../../../../../../../../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🗃️byte-reference/🟦️.ts";
import {loadBuiltinFontSources} from "../../../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/📇️catalog/🟦️.ts";
import {CarriedFontAdmissionJob} from "../../../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/📇️catalog/🧺️carried/🟦️.ts";
import {FontOutlineRunJob} from "../../../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/🧵️run/🟦️.ts";
import {UnicodeDataAdmissionJob,loadBuiltinUnicodeSource} from "../../../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/🧵️shape/🌐️unicode/🟦️.ts";
import {fontTestWork} from "../../../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/🧪️testing/🟦️.ts";

const root=new URL("../../../../../../../../../../../../../../",import.meta.url);
const read=async(source:{url:URL})=>new Uint8Array(await Bun.file(source.url).arrayBuffer());
const limits={maxFontBytes:67108864,maxTables:128,maxGlyphs:65536,maxPoints:1048576,maxContours:65536,maxComponents:262144,maxDepth:32,maxSegments:65536,maxWork:1e9};
const drive=(job:{advance(grant:number,work:ReturnType<typeof fontTestWork>):{done:boolean}})=>{while(!job.advance(4096,fontTestWork(4096)).done){}};
const address=(chunk:Uint8Array)=>{const tree=new ByteTreeJob(chunk.length);return tree.push(chunk);};

test("a chosen font file reaches a second participant and draws the same outlines there",async()=>{
  const bytes=new Uint8Array(await Bun.file(new URL(encodeURI(law.file),root)).arrayBuffer());

  const author=new Map<string,Uint8Array>(),intake=new FontIntake(bytes,[],0);
  for(let step=intake.step();step!==null;step=intake.step())author.set(step.address,step.chunk.slice());
  const{asset,root:rootBlob}=intake.finish();
  author.set(asset.root,rootBlob);
  expect([asset.family,asset.byteSize]).toEqual([law.family,bytes.length]);

  const peer=new Map<string,Uint8Array>([[asset.root,author.get(asset.root)!]]);
  const carried=[["font-1",asset.family,asset.weight,asset.italic]] as const;
  const listed=fontEntries(law.bundled as never,carried,[],law.query);
  expect(listed.map(entry=>[entry.family,entry.bundled,entry.missing])).toEqual([[law.family,null,false]]);
  expect(resolveTextFont({family:asset.family},asset.weight,asset.italic,"Anta",carried)).toEqual({asset:"font-1",notice:null});

  const chunks=byteChunks(asset,peer.get(asset.root)!),arrived=new Uint8Array(asset.byteSize);
  let at=0;
  for(const chunk of chunks){
    const received=author.get(chunk.hash)!.slice();
    expect([received.length,address(received)]).toEqual([chunk.bytes,chunk.hash]);
    arrived.set(received,at);at+=chunk.bytes;
  }
  expect(Buffer.from(arrived).equals(Buffer.from(bytes))).toBe(true);

  const fallback=(await loadBuiltinFontSources(law.family,read)).filter(source=>source.family!==law.family);
  const admission=new CarriedFontAdmissionJob(arrived,fallback,limits);drive(admission);
  const unicode=new UnicodeDataAdmissionJob(await loadBuiltinUnicodeSource(read));drive(unicode);
  const run=new FontOutlineRunJob(admission.result(),{text:law.text,size:law.size,origin:[0,0],lineHeight:1.2,kerning:true,outlines:true},limits,unicode.result());drive(run);

  const ours=[...run.result().segments].flatMap(segment=>"to" in segment?[segment]:[]);
  const theirs=opentype.parse(bytes.slice().buffer).getPath(law.text,0,law.size,law.size,{kerning:true}).commands.flatMap(command=>command.type==="Z"?[]:[command]);
  const box=(points:number[][])=>[Math.min(...points.map(point=>point[0]!)),Math.min(...points.map(point=>point[1]!)),Math.max(...points.map(point=>point[0]!)),Math.max(...points.map(point=>point[1]!))];
  const mine=box(ours.map(segment=>[...(segment as{to:readonly number[]}).to]));
  box(theirs.map(command=>[command.x,command.y])).forEach((value,index)=>expect(mine[index]!).toBeCloseTo(value,3));
  expect(theirs.every(command=>ours.some(segment=>{const[x,y]=(segment as{to:readonly number[]}).to;return Math.hypot(x!-command.x,y!-command.y)<1e-3;}))).toBe(true);
},120000);
