const fs=require('fs');const path=require('path');const crypto=require('crypto');const assert=require('assert').strict;const Ajv=require('ajv');
const root=process.argv[2];if(!root)throw Error('synthetic scratch path required');if(typeof fs.constants.O_NOFOLLOW!=='number')throw Error('nofollow unavailable');
const schema=JSON.parse(fs.readFileSync(path.join(__dirname,'conflict-classifier.schema.json'))),fixture=JSON.parse(fs.readFileSync(path.join(__dirname,'working-preimage-cases.json'))),validate=new Ajv({allErrors:true,strict:false}).compile(schema);
const same=(a,b)=>a.dev===b.dev&&a.ino===b.ino&&a.mode===b.mode&&a.nlink===b.nlink&&a.size===b.size&&a.mtimeNs===b.mtimeNs&&a.ctimeNs===b.ctimeNs;
let checked=0;for(const row of fixture.cases){if(row.error)continue;const leaf=path.join(root,row.name,'dir','item');let value=null;
 try{const before=fs.lstatSync(leaf,{bigint:true});if(before.isSymbolicLink()){const first=fs.readlinkSync(leaf);assert.equal(fs.readlinkSync(leaf),first);assert(same(before,fs.lstatSync(leaf,{bigint:true})));value={operation:'link',target:first};}
  else{assert(before.isFile());const fd=fs.openSync(leaf,fs.constants.O_RDONLY|fs.constants.O_NOFOLLOW);try{const opened=fs.fstatSync(fd,{bigint:true});assert(same(before,opened));const data=fs.readFileSync(fd);assert(same(opened,fs.fstatSync(fd,{bigint:true})));assert(same(opened,fs.lstatSync(leaf,{bigint:true})));value={operation:'put',sha256:crypto.createHash('sha256').update(data).digest('hex'),bytes:data.length,executable:(Number(opened.mode)&0o111)!==0};}finally{fs.closeSync(fd);}}
 }catch(error){if(error.code!=='ENOENT')throw error;}
 assert.deepEqual(value,row.expected,row.name);assert(validate({working:value,staged:null,heldQueue:null,observedSnapshot:null}),JSON.stringify(validate.errors));checked++;
}
console.log(`${checked} independent synthetic preimages and AJV states passed`);
