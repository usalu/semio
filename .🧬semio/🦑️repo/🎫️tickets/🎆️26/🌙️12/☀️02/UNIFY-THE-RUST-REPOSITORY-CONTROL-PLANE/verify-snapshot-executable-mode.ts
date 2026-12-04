import {chmod,writeFile,mkdir,mkdtemp,rm,readFile} from 'node:fs/promises';
import {join} from 'node:path';import {pathToFileURL} from 'node:url';
const stage=process.env.SEMIO_PROOF_SOURCE!,binary=process.env.SEMIO_PROOF_NATIVE_REPO!,base=process.env.SEMIO_PROOF_SCRATCH!;
const module=join(stage,'🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts');
const {captureCheckoutSnapshotV1,verifyCheckoutSnapshotV1}=await import(pathToFileURL(module).href);
const scratch=await mkdtemp(join(base,'mode-')),root=join(scratch,'w'),state=join(scratch,'s');
try{
 await mkdir(root);await writeFile(join(root,'run.sh'),'#!/bin/sh\nexit 0\n');await chmod(join(root,'run.sh'),0o755);await writeFile(join(root,'plain.txt'),'unchanged\n');await chmod(join(root,'plain.txt'),0o644);
 const cut=await captureCheckoutSnapshotV1({workspace:root,state,entries:['run.sh','plain.txt'],readOnly:false,retention:{minimumFreeBytes:0},environment:{SEMIO_LANGUAGE:'en'}});
 const rows=await readFile(join(cut.root,'.snapshot.rows'),'utf8');let calls=0;
 const native={maximumFiles:1024,read:async(paths:string[])=>{calls++;const p=Bun.spawn([binary,'--inventory-source-digests-v1'],{cwd:cut.root,stdin:'pipe',stdout:'pipe',stderr:'pipe'});p.stdin.write(JSON.stringify({version:1,paths}));p.stdin.end();const [status,out,err]=await Promise.all([p.exited,p.stdout.text(),p.stderr.text()]);if(status!==0||err)throw Error(`native observer failed ${status}: ${err}`);const data=JSON.parse(out);if(data.version!==1||data.digests.length!==paths.length)throw Error('invalid native observation');return data.digests;}};
 const verify=async(label:string)=>{const a=await verifyCheckoutSnapshotV1(cut.root,{strictLinks:true});const b=await verifyCheckoutSnapshotV1(cut.root,{strictLinks:true,fileObserver:native});console.log(JSON.stringify({label,ts:a,native:b,nativeCalls:calls}));};
 console.log(JSON.stringify({rows}));await verify('baseline');await chmod(join(cut.root,'run.sh'),0o644);await verify('executable-removed');await chmod(join(cut.root,'run.sh'),0o755);await chmod(join(cut.root,'plain.txt'),0o755);await verify('executable-added');
}finally{await rm(scratch,{recursive:true,force:true});}
