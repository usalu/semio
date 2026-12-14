import {test,expect} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {testScratchRootV1} from "../../../../../../🧪️testing/🏖️sandbox/🟦️.ts";
import {nativeImageConsumersV1,nativeImageLinkedV1,requireNativeImageUnlinkedV1} from "../🟦️.ts";
import corpus from "./🧷️consumers.json";

type CaseV1=(typeof corpus.cases)[number];
const oracle=`d="$1"; up="$2"; out=""
case "$d" in */.cache/b/*) ;; *) echo; exit 0;; esac
l="$(dirname "$(dirname "$(dirname "$d")")")/node_modules"
if [ -L "$l" ]; then t="$(readlink "$l")"; case "$t" in "$d"/*) if [ -e "$l" ]; then out="$out root-link"; elif [ "$up" = 0 ]; then out="$out detached-link"; fi;; esac; fi
if [ "$up" = 1 ]; then
 [ -n "$(find "$d/m/j" -mindepth 1 -maxdepth 1 2>/dev/null | grep -E '/[a-f0-9]{20}$')" ] && out="$out generation"
 [ -n "$(find "$d/m/pointer" -mindepth 1 -maxdepth 1 -name '?*.pointer.json' 2>/dev/null)" ] && out="$out pointer"
 [ -n "$(find "$d/m/consumer" -mindepth 1 -maxdepth 1 -name '?*.consumer.json' 2>/dev/null)" ] && out="$out consumer"
fi
echo $out`;

function layoutV1(row:CaseV1):Readonly<{root:string;directory:string}>{
 const root=realpathSync(mkdtempSync(join(testScratchRootV1(),"consumers-"))),directory=join(root,row.under),mount=join(directory,"m"),store=join(mount,"j","895d950eb0a479e27a96","node_modules");
 mkdirSync(mount,{recursive:true});
 for(const name of row.generations)mkdirSync(join(mount,"j",name),{recursive:true});
 for(const name of row.pointers){mkdirSync(join(mount,"pointer"),{recursive:true});writeFileSync(join(mount,"pointer",name),"{}");}
 for(const name of row.consumers){mkdirSync(join(mount,"consumer"),{recursive:true});writeFileSync(join(mount,"consumer",name),"{}");}
 const link=join(root,"node_modules");
 if(row.link==="live"){mkdirSync(store,{recursive:true});symlinkSync(store,link);}
 if(row.link==="dangling")symlinkSync(join(mount,"j","gone","node_modules"),link);
 if(row.link==="other"){mkdirSync(join(root,".cache","b","g","m","j","x","node_modules"),{recursive:true});symlinkSync(join(root,".cache","b","g","m","j","x","node_modules"),link);}
 if(row.link==="directory")mkdirSync(link);
 return{root,directory};
}

test("the consumers of an image agree with the corpus and with an independent POSIX oracle",()=>{
 for(const row of corpus.cases){
  const{root,directory}=layoutV1(row);
  try{
   const actual=nativeImageConsumersV1(directory,()=>row.mounted).map(consumer=>consumer.kind),shell=spawnSync("/bin/sh",["-c",oracle,"oracle",directory,row.mounted?"1":"0"],{encoding:"utf8"});
   expect(shell.status,row.name).toBe(0);
   expect(actual as unknown,row.name).toEqual(row.expect);
   expect(shell.stdout.trim().split(/\s+/u).filter(Boolean),row.name).toEqual(row.expect);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("retirement of an image with a live consumer is refused before anything detaches, and an unused image is admitted",()=>{
 const used=corpus.cases.find(row=>row.name.startsWith("the root node_modules link"))!,free=corpus.cases[0]!;
 const first=layoutV1(used),second=layoutV1(free);
 try{
  expect(()=>requireNativeImageUnlinkedV1(first.directory)).toThrow("Live consumer (root-link)");
  expect(nativeImageLinkedV1(first.directory)).toBe(true);
  expect(()=>requireNativeImageUnlinkedV1(second.directory)).not.toThrow();
  expect(nativeImageLinkedV1(second.directory)).toBe(false);
 }finally{rmSync(first.root,{recursive:true,force:true});rmSync(second.root,{recursive:true,force:true});}
});
