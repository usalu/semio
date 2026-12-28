"""🏚️ Builds sandbox-owner-stage on live: the unit of an attached image is the folder that carries the `owner.json`, found from the image upward as deep as the layout places one. New test data lies in `sandbox-owner/`."""
import hashlib,json,os,re,shutil
R='/Users/ueli/Documents/semio/';H=os.path.dirname(os.path.abspath(__file__))+'/sandbox-owner/';S=os.path.expanduser('~/.local/share/semio/sandbox-owner-stage/')
P='🧰️framework/🔨️modules/🏃️process/🧪️testing/🏖️sandbox/';U=P+'🧪️tests/🏚️stranded-images/';bases={};files={}
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base')
def edit(path,*pairs):
    data=open(R+path,'rb').read();h=hashlib.sha256(data).hexdigest();bases[path]=h;open(S+'base/'+h,'wb').write(data);t=data.decode()
    for a,b in pairs:
        assert t.count(a)==1,(path[-50:],a[:80],t.count(a));t=t.replace(a,b)
    files[path]=t

p=P+'🖼️images/🟦️.ts'
text=open(R+p,encoding='utf8').read()
def between(a,b):
    i=text.index(a);return text[i:text.index(b,i)]
edit(p,
 ('import { join, resolve, sep } from "node:path";\n','import { dirname, join, resolve, sep } from "node:path";\nimport protocol from "../🔣️.json" with { type: "json" };\n'),
 (between('/** 🏚️ One attached disk image whose backing file lies in a unit','export type StrandedImageFactsV1')+between('export type StrandedImageFactsV1','/** 🔎️ Picks the attached images'),
  '''/** 🏚️ What one folder on the way to an attached image says: the process its `owner.json` names, or that the file is there but names none that can be read, and how long the folder has been untouched. */
export type StrandedImageFactsV1 = Readonly<{ pid?: number; unreadable?: boolean; ageMilliseconds: number }>;

'''),
 (between('/** 🔎️ Picks the attached images','/** 💿️ Detaches the images'),
  '''/** 🔎️ Picks the attached images that no live owner holds. The owner of an image is the nearest `owner.json` above it, looked for no deeper below `root` than the layout places one (`ownerDepth`): a dead process releases the image, a living or an unreadable one keeps it. Without any, the image is released once its innermost folder was untouched for the grace period. Pure and language-agnostic.
 * @see detachStrandedDiskImagesV1 */
export function strandedDiskImagesV1(root: string, attached: readonly Readonly<{ image: string; target: string; device: string }>[], facts: (folder: string) => StrandedImageFactsV1, alive: (pid: number) => boolean, graceMilliseconds: number, depth: number = protocol.layout.ownerDepth): readonly Readonly<{ image: string; target: string; device: string }>[] {
  const prefix = root + sep;
  return attached.filter(row => {
    if (!row.image.startsWith(prefix)) return false;
    const folders = row.image.slice(prefix.length).split(sep).slice(0, -1), folder = (levels: number): string => join(root, ...folders.slice(0, levels));
    for (let levels = Math.min(depth, folders.length); levels > 0; levels--) {
      const known = facts(folder(levels));
      if (known.unreadable) return false;
      if (known.pid !== undefined) return !alive(known.pid);
    }
    return facts(folder(folders.length)).ageMilliseconds > graceMilliseconds;
  });
}

'''),
 ('the owner is the `owner.json` of the unit, a unit without one counts once it has been quiet for the grace period.','the owner is the nearest `owner.json` above the image, an image without one counts once its innermost folder has been quiet for the grace period.'),
 (between('  const now = options.now ?? Date.now(), owner','  const detached: string[] = [];'),
  '''  const now = options.now ?? Date.now(), owner = options.owner ?? protocol.layout.owner, alive = options.alive ?? ((pid: number) => { try { process.kill(pid, 0); return true; } catch (error) { return (error as NodeJS.ErrnoException).code === "EPERM"; } });
  const facts = (folder: string): StrandedImageFactsV1 => {
    let age = 0;
    try { age = now - statSync(folder).mtimeMs; } catch {}
    try {
      const pid = (JSON.parse(readFileSync(join(folder, owner), "utf8")) as { pid?: unknown }).pid;
      return Number.isSafeInteger(pid) && (pid as number) > 0 ? { pid: pid as number, ageMilliseconds: age } : { unreadable: true, ageMilliseconds: age };
    } catch (error) {
      const code = (error as NodeJS.ErrnoException).code;
      return code === "ENOENT" || code === "ENOTDIR" ? { ageMilliseconds: age } : { unreadable: true, ageMilliseconds: age };
    }
  };
'''))
if 'dirname(' not in files[p].split('protocol from',1)[1]:files[p]=files[p].replace('import { dirname, join, resolve, sep }','import { join, resolve, sep }')

edit(P+'🔣️.json',('"owner": "owner.json",','"owner": "owner.json",\n    "ownerDepth": 2,'))
schema=json.loads(open(R+P+'🧬️schema/🔣️.json',encoding='utf8').read())
raw=open(R+P+'🧬️schema/🔣️.json',encoding='utf8').read()
block=raw[raw.index('"layout": {\n'):];block=block[:block.index('"properties": {')+len('"properties": {')]
indent=re.search(r'"required": \[\n(\s*)"parent",',block).group(1)
edit(P+'🧬️schema/🔣️.json',(block,block.replace('"owner",\n','"owner",\n'+indent+'"ownerDepth",\n',1)+'\n'+indent[:-2]+'"ownerDepth": {"type": "integer", "minimum": 1},'))

p=U+'🟦️.ts'
add=open(H+'testadd.ts',encoding='utf8').read()
edit(p,
 ('import {expect,test} from "bun:test";\n','import {expect,test} from "bun:test";\nimport {spawnSync} from "node:child_process";\nimport {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";\nimport {tmpdir} from "node:os";\nimport {dirname,join,relative,sep} from "node:path";\nimport protocol from "../../🔣️.json" with {type:"json"};\nimport levels from "./🧫️fixtures/🗂️levels.json" with {type:"json"};\nimport {createTestSandboxV1} from "../../📁️root/🟦️.ts";\nimport {testSandboxParentV1} from "../../📐️layout/🟦️.ts";\n'),
 ('import {strandedDiskImagesV1} from "../../🖼️images/🟦️.ts";\n','import {detachStrandedDiskImagesV1,strandedDiskImagesV1} from "../../🖼️images/🟦️.ts";\n\nconst layout=protocol.layout;\n'))
files[p]+=add
for name,target in (('levels.json','🧫️fixtures/🗂️levels.json'),('oracle.py','🐍️.py')):
    assert not os.path.exists(R+U+target);bases[U+target]=None;files[U+target]=open(H+name,encoding='utf8').read()
for path,content in files.items():
    os.makedirs(os.path.dirname(S+'tree/'+path),exist_ok=True);open(S+'tree/'+path,'w',encoding='utf8').write(content)
json.loads(files[P+'🔣️.json']);json.loads(files[P+'🧬️schema/🔣️.json'])
json.dump({"version":1,"id":"sandbox-owner-stage","lane":"agent","title":"The owner of an attached image is looked for where the sandbox layout writes it","after":[],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(files),'files')
