import pathlib,difflib,sys,json
B='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/'
done={}
def edit(rel,pairs):
    f=pathlib.Path(B+rel); old=f.read_text(encoding='utf-8'); new=old
    for a,b in pairs:
        assert new.count(a)==1,(a[:60],new.count(a)); new=new.replace(a,b)
    done[B+rel]=(old,new)
edit('🐚️Shell/🔒️boot-and-locks/🟦️.ts',[('export function resolveBootExampleId(','''export function bootsExampleV1(hostMode: boolean, documentInitialized: boolean, staticSite: boolean): boolean {
  return !hostMode && !documentInitialized && !staticSite;
}

export function resolveBootExampleId(''')])
P='🏛️ShellHost/📋️panel-hosting/🔶️brand/🟦️.tsx'
edit(P,[('import { resolveBootExampleId } from "../../../🐚️Shell/🔒️boot-and-locks/🟦️.ts";','import { bootsExampleV1, resolveBootExampleId } from "../../../🐚️Shell/🔒️boot-and-locks/🟦️.ts";\nimport { staticSiteV1 } from "../../../🛠️ShellHelpers/🧊️static-site/🟦️.ts";'),
 ('!hostMode && !session?.documentInitialized,useCallback(','bootsExampleV1(hostMode,session?.documentInitialized === true,staticSiteV1()),useCallback(')])
T=B+'🐚️Shell/🔒️boot-and-locks/🧪️tests/🫙️empty-start/'
done[T+'🔣️.json']=('',json.dumps({"cases":[{"name":"a fresh document of an app opens its example","hostMode":False,"initialized":False,"staticSite":False,"boots":True},{"name":"the website starts empty","hostMode":False,"initialized":False,"staticSite":True,"boots":False},{"name":"an existing document is left alone","hostMode":False,"initialized":True,"staticSite":False,"boots":False},{"name":"a host opens nothing","hostMode":True,"initialized":False,"staticSite":False,"boots":False}]})+'\n')
done[T+'🟦️.ts']=('','''/** 🫙️ Which fresh documents open their example by themselves. */
import { expect, test } from "bun:test";
import { bootsExampleV1 } from "../../🟦️.ts";
import law from "./🔣️.json" with { type: "json" };

test("the website starts with an empty document", () => {
  for (const row of law.cases) expect([row.name, bootsExampleV1(row.hostMode, row.initialized, row.staticSite)]).toEqual([row.name, row.boots]);
});
''')
diff=''
for rel,(o,n) in done.items():
    p=pathlib.Path(rel); p.parent.mkdir(parents=True,exist_ok=True); p.write_text(n,encoding='utf-8')
    diff+=''.join(difflib.unified_diff(o.splitlines(True),n.splitlines(True),('a/'+rel) if o else '/dev/null','b/'+rel))
(pathlib.Path(sys.argv[1])/'website-starts-empty-on-l2n.patch').write_text(diff,encoding='utf-8'); print('ok')
