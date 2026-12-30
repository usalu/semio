import {createHash} from 'node:crypto';
import {lstat,open,writeFile} from 'node:fs/promises';
import {join} from 'node:path';
const sha=x=>typeof x==='string'&&/^[a-f0-9]{64}$/u.test(x);
/** 🧾 Validates exact bilingual report structure and fixture claims. */
export function validateWide(value){
 if(!Array.isArray(value)||value.length!==4)return false;
 return ['en','de'].every((locale,index)=>{
  const row=value[index*2],log=value[index*2+1],e=row?.evidence,f=e?.fixture;
  if(row?.step!==locale+': wide Compare preserves listed changes'||row.pass!==true||e?.phase!=='complete'||e.error!==''||e.statusRetired!==true||!f||f.pages!==105||f.changes!==105||f.listed!==100||f.omitted!==5||JSON.stringify(f.first)!==JSON.stringify(['OLD001','NEW001'])||JSON.stringify(f.last)!==JSON.stringify(['OLD100','NEW100'])||JSON.stringify(f.readers)!==JSON.stringify(['pymupdf','pypdf'])||!sha(f.beforeSha256)||!sha(f.afterSha256)||f.beforeSha256===f.afterSha256||!Array.isArray(e.rows)||e.rows.length!==100)return false;
  if(!e.rows.every((pair,i)=>{const n=String(i+1).padStart(3,'0'), title=locale==='en'?'Text changed, page ':'Text geändert, Seite ';return Array.isArray(pair)&&pair.length===2&&pair[0]===i&&typeof pair[1]==='string'&&pair[1].length<=240&&(pair[1]===title+(i+1)+': OLD'+n+' → NEW'+n||pair[1]==='● '+title+(i+1)+': OLD'+n+' → NEW'+n)}))return false;
  return e.omitted===(locale==='en'?'Further differences not listed: 5':'Weitere, nicht aufgeführte Unterschiede: 5')&&log?.step===locale+' compare wide: no console errors beyond known noise'&&log.pass===true&&Array.isArray(log.evidence?.faults)&&log.evidence.faults.length===0&&Array.isArray(log.evidence?.intended)&&log.evidence.intended.length===0;
 });
}
async function directory(path){if(!(await lstat(path)).isDirectory())throw Error('nonphysical evidence directory');}
async function file(path,limit){const before=await lstat(path,{bigint:true});if(!before.isFile()||before.size>BigInt(limit))throw Error('invalid evidence file');const handle=await open(path,'r');try{const first=await handle.stat({bigint:true});if(!first.isFile()||first.dev!==before.dev||first.ino!==before.ino)throw Error('evidence replaced');const data=await handle.readFile();const last=await handle.stat({bigint:true});if(first.ino!==last.ino||first.size!==last.size||first.mtimeNs!==last.mtimeNs||BigInt(data.length)!==last.size)throw Error('evidence changed');return data}finally{await handle.close()}}
/** 🛡️ Requires the report and both locale-owned fixture files to match their evidence hashes. */
export async function readWideEvidence(output){
 try{await directory(output);const browser=join(output,'browser');await directory(browser);const bytes=await file(join(browser,'journey.json'),1024*1024);const value=JSON.parse(bytes.toString('utf8'));if(!validateWide(value))return {pass:false,reason:'invalid-journey'};
 const artifacts=[];for(const [i,locale] of ['en','de'].entries()){const dir=join(browser,'compare-wide-'+locale);await directory(dir);const f=value[i*2].evidence.fixture;for(const [name,expected] of [['before.pdf',f.beforeSha256],['after.pdf',f.afterSha256]]){const data=await file(join(dir,name),16*1024*1024),digest=createHash('sha256').update(data).digest('hex');if(digest!==expected)return {pass:false,reason:'fixture-digest-mismatch'};artifacts.push({locale,name,bytes:data.length,sha256:digest})}}
 return {pass:true,journeySha256:createHash('sha256').update(bytes).digest('hex'),artifacts};
 }catch(error){return {pass:false,reason:error?.code==='ENOENT'?'missing-evidence':'invalid-evidence'}}
}

/** 🏁 Rechecks the candidate and exclusively publishes one terminal receipt. */
export async function publishWideTerminal({output,site,code,expected,verify}){
 const evidence=await readWideEvidence(output);let siteIdentity=null,siteError='';
 try{siteIdentity=await verify();if(!sha(expected?.sha256)||!sha(expected?.captureSha256)||siteIdentity?.sha256!==expected.sha256||siteIdentity?.captureSha256!==expected.captureSha256)throw Error('candidate identity mismatch')}catch(error){siteError=String(error).slice(0,1000)}
 const pass=code===0&&evidence.pass===true&&!siteError;
 const terminal={site,siteIdentity,childExit:code,evidence,siteError,pass};
 await writeFile(join(output,'terminal.json'),JSON.stringify(terminal,null,2)+'\n',{flag:'wx'});return terminal;
}
