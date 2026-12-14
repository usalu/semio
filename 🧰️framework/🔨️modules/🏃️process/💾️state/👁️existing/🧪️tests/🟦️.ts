import{test,expect}from"bun:test";
import{mkdirSync,mkdtempSync,rmSync,writeFileSync,symlinkSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{spawnSync}from"node:child_process";
import Ajv from"ajv";
import{createIssuedResourceControlV1}from"@semio-tech/process/routing";
import{withGraphTestInvocationV1}from"../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🕸️graph/🧰️support/🟦️.ts";
import{captureNativePersistentStateTreeContentsV1}from"../🟦️.ts";
import schema from"../🧬️schema/🔣️.json";
import fixture from"./🧫️fixtures/🔣️.json";

const oracle=`import hashlib,json,os,stat,sys
root=sys.argv[1]
rows=[]
def walk(path,rel):
    st=os.lstat(path)
    if stat.S_ISDIR(st.st_mode):
        rows.append(dict(path=rel,kind='directory',mode=stat.S_IMODE(st.st_mode)))
        for n in os.listdir(path): walk(os.path.join(path,n),(rel+'/'+n) if rel else n)
    else:
        b=open(path,'rb').read()
        rows.append(dict(path=rel,kind='file',mode=stat.S_IMODE(st.st_mode),bytes=str(len(b)),sha256=hashlib.sha256(b).hexdigest()))
walk(root,'')
rows.sort(key=lambda r:r['path'].encode())
text=''.join(json.dumps(r,separators=(',',':'))+'\\n' for r in rows)
print(json.dumps(dict(sha256=hashlib.sha256(text.encode()).hexdigest(),files=sum(r['kind']=='file' for r in rows),directories=sum(r['kind']=='directory' for r in rows),bytes=str(sum(int(r.get('bytes','0')) for r in rows)))))`;
const python=()=>Bun.which("python3")??Bun.which("python")??(()=>{throw Error("Independent Python oracle required");})();

test("the State fixture and the Contents definition obey the strict existing-read schema",()=>{
 const ajv=new Ajv({strict:false});ajv.addSchema(schema);
 expect(ajv.validate({$ref:schema.$id+"#/definitions/Fixture"},fixture),JSON.stringify(ajv.errors)).toBe(true);
 expect(schema.definitions.Protocol.const).toMatchObject({existingOnly:true,mode:"shared",mutations:false});
});

test("the State tree digest equals the independent Python reading of every fixture tree and refuses links",()=>withGraphTestInvocationV1(async original=>{
 const control=createIssuedResourceControlV1(original,"State:existing-tree-law",0),ajv=new Ajv({strict:false});ajv.addSchema(schema);
 for(const tree of fixture.trees){
  const root=mkdtempSync(join(tmpdir(),"state-tree-"));
  try{
   for(const directory of tree.directories)mkdirSync(join(root,directory));
   for(const file of tree.files)writeFileSync(join(root,file.path),file.text);
   const mine=await captureNativePersistentStateTreeContentsV1(root,control),run=spawnSync(python(),["-I","-c",oracle,root],{encoding:"utf8"});
   expect(run.status,run.stderr).toBe(0);
   expect(mine,tree.id).toEqual(JSON.parse(run.stdout));
   expect(ajv.validate({$ref:schema.$id+"#/definitions/Contents"},mine),tree.id).toBe(true);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
 const root=mkdtempSync(join(tmpdir(),"state-tree-"));
 try{writeFileSync(join(root,"a"),"x");symlinkSync(join(root,"a"),join(root,"b"));await expect(captureNativePersistentStateTreeContentsV1(root,control)).rejects.toThrow("symbolic links");}finally{rmSync(root,{recursive:true,force:true});}
}));
