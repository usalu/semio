import {execFile} from 'node:child_process';
import {promisify} from 'node:util';
import {resolve,join} from 'node:path';
import {lstat,readFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {fileURLToPath} from 'node:url';
const exec=promisify(execFile);
const original=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf');
const oracle=fileURLToPath(new URL('./compressed-attachment-proof.py',import.meta.url));
const names=mode=>mode==='cancel'
 ? ['picker-requested','picker-ready','file-selected','cancel-visible','cancel-click-completed','cancel-notice','prior-rows-verified','prior-save-verified']
 : ['open-requested','open-notice','attachment-visible','download-event','download-saved','save-verified'];
const timeline=(items,check)=>Array.isArray(items)&&items.every((item,index)=>item&&Number.isFinite(item.atMs)&&item.atMs>=0&&(index===0||item.atMs>=items[index-1].atMs)&&check(item,index));
export function validCompressedAttachmentCohort(job,rows){
 if(job.name!=='compressed-attachment'||job.script!=='compressed-attachment-journey.ts'||!Array.isArray(job.args)||job.args.length||!Array.isArray(rows)||rows.length!==12)return false;
 let at=0;for(const locale of ['en','de'])for(const mode of ['small','large','cancel']){
  const row=rows[at++],consoleRow=rows[at++],e=row?.evidence,c=consoleRow?.evidence;
  if(row?.step!==locale+': compressed attachment '+mode||row.pass!==true||!e||e.mode!==mode||e.phase!=='complete'||e.error!==''||!Array.isArray(e.progress)||e.progress.length>200||!timeline(e.progress,group=>Object.keys(group).length===2&&Object.hasOwn(group,'atMs')&&Object.hasOwn(group,'text')&&Array.isArray(group.text)&&group.text.length>0&&group.text.every(text=>typeof text==='string'&&text.length<=500))||!Array.isArray(e.checkpoints)||e.checkpoints.length!==names(mode).length||!timeline(e.checkpoints,(point,index)=>Object.keys(point).length===2&&Object.hasOwn(point,'atMs')&&point.name===names(mode)[index]))return false;
  if(consoleRow?.step!==locale+' compressed attachment '+mode+': no console errors beyond known noise'||consoleRow.pass!==true||!Array.isArray(c?.faults)||c.faults.length||!Array.isArray(c?.intended))return false;
 }return true;
}
/** 🧾️ Reopens only local job artifacts with two pinned PDF readers; offline fallback cannot fetch packages. */
export async function reconcileCompressedAttachment(directory, run=exec){
 const fixtures=join(directory,'compressed-attachment-fixtures');
 if(!(await lstat(fixtures)).isDirectory())throw Error('compressed attachment fixture directory invalid');
 const files=[join(directory,'journey.json'),join(fixtures,'small.pdf'),join(fixtures,'large.pdf')];
 for(const locale of ['en','de']){for(const mode of ['small','large'])files.push(join(directory,locale+'-compressed-'+mode+'.bin'),join(directory,locale+'-compressed-'+mode+'-saved.pdf'));files.push(join(directory,locale+'-compressed-cancel-previous.pdf'));}
 const snapshot=async file=>{const before=await lstat(file);if(!before.isFile()||before.size>16*1024*1024)throw Error('compressed attachment artifact invalid');const bytes=await readFile(file);const after=await lstat(file);if(!after.isFile()||before.dev!==after.dev||before.ino!==after.ino||before.size!==after.size||before.mtimeMs!==after.mtimeMs||bytes.length!==after.size)throw Error('compressed attachment artifact changed');return createHash('sha256').update(bytes).digest('hex')};
 const hashes=[];for(const file of files)hashes.push(await snapshot(file));
 const configured=process.env.PDF_ACCEPTANCE_PYTHON;
 const args=configured?['capacity','run','--memory=256','--',configured,'-I',oracle,'reconcile',directory,original]:['tools','exec','--light','uv','--','run','--offline','--no-project','--with','pymupdf==1.26.7','--with','pypdf[crypto]','python','-I',oracle,'reconcile',directory,original];
 const {stdout}=await run('repo',args,{timeout:120_000,maxBuffer:1024*1024});
 let report;for(const line of stdout.trim().split('\n').reverse()){try{const candidate=JSON.parse(line);if(candidate?.schema==='semio.pdf.compressed-attachment-evidence/v1'){report=candidate;break}}catch{}}
 for(let i=0;i<files.length;i++)if(await snapshot(files[i])!==hashes[i])throw Error('compressed attachment artifact changed');
 if(!report||!Array.isArray(report.reports)||report.reports.length!==6||report.reports.some((value,index)=>value.locale!==['en','de'][Math.floor(index/3)]||value.mode!==['small','large','cancel'][index%3]))throw Error('compressed attachment reconciliation invalid');
 return report;
}
