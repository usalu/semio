import fs from 'node:fs';import path from 'node:path';import crypto from 'node:crypto';import {fileURLToPath} from 'node:url';import {applyPatch,createTwoFilesPatch,parsePatch} from 'diff';
const root='/Users/ueli/Documents/semio',ticket=path.dirname(fileURLToPath(import.meta.url));let member=new Map();

const sections=['core','flow','sql-ts','sql-rust','semantic','tests','flow-test','native-sql-test','exhaustive','host-test'];let files=new Map();
for(const section of sections)for(const patch of parsePatch(fs.readFileSync(path.join(ticket,'spot-'+section+'.patch'),'utf8'))){let name=patch.oldFileName,file=path.join(root,name),before=files.get(name)??member.get(name)??fs.readFileSync(file,'utf8'),after=applyPatch(before,patch);if(after===false)throw Error(section+': '+name);files.set(name,after);}
let output='',anchors={};for(const [name,after] of files){let before=member.get(name)??fs.readFileSync(path.join(root,name),'utf8');output+=createTwoFilesPatch('a/'+name,'b/'+name,before,after,'','',{context:3});anchors[name]=crypto.createHash('sha256').update(before).digest('hex');}
fs.writeFileSync(path.join(ticket,'spot-combined.patch'),output);fs.writeFileSync(path.join(ticket,'spot-anchors.json'),JSON.stringify(anchors,null,2)+'\n');console.log('Verified member overlay and composed '+files.size+' dependent files');
