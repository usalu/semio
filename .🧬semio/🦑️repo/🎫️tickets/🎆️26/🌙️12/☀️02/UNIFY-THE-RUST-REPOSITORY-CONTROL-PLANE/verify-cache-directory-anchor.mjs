/** 🧪️ Runs the retained directory anchor owner against the neutral cache custody corpus. */
import {linkSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const root=resolve(process.env.SEMIO_WORKSPACE_ROOT??process.cwd());
const owner="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory";
const cache="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status";
const {nativeDirectoryAnchorBytesV1,nativeDirectoryLayoutV1,observeNativeDirectoryIdentityV1,observeNativeDirectoryStateV1}=await import(pathToFileURL(join(root,owner,"🟦️.ts")).href);
const fixture=await Bun.file(join(root,cache,"🧪️tests/🧫️fixtures/directory-anchor.json")).json();
const oracle=`
import json, os, stat, sys
with open(sys.argv[1], 'rb') as file:
    raw = file.read()
    identity = os.fstat(file.fileno())
value = json.loads(raw)
volume = os.lstat(sys.argv[2])
canonical = {name: value[name] for name in ('version', 'kind', 'filesystemBytes', 'maximumPhysicalBytes', 'underlying')}
canonical['underlying'] = {name: value['underlying'][name] for name in ('dev', 'ino', 'mode')}
if 'caseFold' in value:
    canonical['caseFold'] = value['caseFold']
wire = (json.dumps(canonical, separators=(',', ':'), ensure_ascii=False) + '\\n').encode()
original = dict(dev=str(volume.st_dev), ino=str(volume.st_ino), mode=volume.st_mode)
print(json.dumps(stat.S_ISREG(identity.st_mode) and identity.st_nlink == 1 and raw == wire and value['underlying'] == original))
`;
const scratch=mkdtempSync(join(import.meta.dir,"🗑️generated","cache-anchor-"));
try {
  for(const sample of fixture.cases){
    const directory=join(scratch,sample.id);
    const layout=nativeDirectoryLayoutV1(directory);
    mkdirSync(layout.volume,{recursive:true});
    mkdirSync(layout.root);
    const original=observeNativeDirectoryIdentityV1(layout.volume);
    const underlying={...original,mode:sample.mutation==="mode"?original.mode^0o200:original.mode};
    let bytes=nativeDirectoryAnchorBytesV1({filesystemBytes:fixture.filesystemBytes,maximumPhysicalBytes:fixture.maximumPhysicalBytes,underlying});
    if(sample.mutation==="noncanonical-whitespace")bytes=Buffer.concat([bytes.subarray(0,1),Buffer.from(" "),bytes.subarray(1)]);
    writeFileSync(layout.anchor,bytes);
    if(sample.mutation==="hard-link")linkSync(layout.anchor,join(directory,"extra"));
    let accepted=false;
    try {accepted=observeNativeDirectoryStateV1(directory)==="attached";}catch{}
    if(accepted!==sample.acceptable)throw Error(sample.id+" observed "+accepted);
    if(process.platform!=="win32"){
      const observed=Bun.spawnSync(["repo","tools","exec","--light","python","--","-c",oracle,layout.anchor,layout.volume],{cwd:root});
      if(observed.exitCode!==0||JSON.parse(observed.stdout.toString())!==accepted)throw Error(sample.id+" disagreed with the physical Python observation: "+observed.stderr.toString());
    }
    console.log(JSON.stringify({id:sample.id,accepted,physicalOracle:process.platform!=="win32"}));
  }
} finally {
  rmSync(scratch,{recursive:true,force:true});
}
