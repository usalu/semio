import { createHash } from 'node:crypto';
import { lstat, open, writeFile } from 'node:fs/promises';
import { join } from 'node:path';

const locales = ['en','de'];
const sha = value => typeof value === 'string' && /^[a-f0-9]{64}$/u.test(value);
const digest = value => createHash('sha256').update(value).digest('hex');
const same = (left,right) => JSON.stringify(left) === JSON.stringify(right);

function localeOutcome(action,consoleRow,locale) {
 const e = action?.evidence, fixture = e?.fixture, success = e?.success;
 const filename = locale === 'en' ? 'pages.zip' : 'seiten.zip';
 if (action?.step !== locale+': PNG progress and cancel' || e?.error !== '' ||
     !sha(fixture?.sha256) || fixture.pages !== 2 || !same(fixture.readers,['pypdf','pymupdf']) ||
     !same(fixture.blue,[0,0,255]) || e.settleMs !== 3000 || e.filename !== filename ||
     !sha(success?.sha256) || success.pages !== 2 || success.width !== 1275 || success.height !== 1650 ||
     !same(success.pixels,[[0,0,255],[0,255,0]]) || !same(success.names,['page-1.png','page-2.png']) ||
     consoleRow?.step !== locale+' PNG progress: no console errors beyond known noise' ||
     consoleRow.pass !== true || !same(consoleRow.evidence?.faults,[]) || !same(consoleRow.evidence?.intended,[])) return 'failed';

 if (e.phase === 'completed-before-cancel' && action.pass === false &&
     ['job','progress'].includes(e.observation) && e.cancelClicked === undefined &&
     e.screenshotSha256 === undefined && e.progress === undefined && same(e.downloads,[filename])) return 'inconclusive';

 const progress = locale === 'en' ? /^(Rendering|Encoding) page [12] of 2 · /u : /^Seite [12] von 2 wird (gerendert|kodiert) · /u;
 return e.phase === 'complete' && action.pass === true &&
   typeof e.taskId === 'string' && e.taskId.startsWith('job:') && progress.test(e.progress ?? '') &&
   sha(e.screenshotSha256) && e.cancelClicked === true && same(e.downloads,[]) ? 'passed' : 'failed';
}

export function pngProgressOutcome(rows) {
 if (!Array.isArray(rows) || rows.length !== locales.length * 2) return 'failed';
 const outcomes = locales.map((locale,i)=>localeOutcome(rows[i*2],rows[i*2+1],locale));
 if (outcomes.includes('failed')) return 'failed';
 return outcomes.includes('inconclusive') ? 'inconclusive' : 'passed';
}

export const validPngProgress = rows => pngProgressOutcome(rows) === 'passed';

async function file(path,limit) {
 const before = await lstat(path,{bigint:true});
 if (!before.isFile() || before.size > BigInt(limit)) throw Error('invalid evidence file');
 const handle = await open(path,'r');
 try {
  const first = await handle.stat({bigint:true});
  if (!first.isFile() || first.dev !== before.dev || first.ino !== before.ino) throw Error('replaced file');
  const data = await handle.readFile(), after = await handle.stat({bigint:true});
  if (first.ino !== after.ino || first.size !== after.size || first.mtimeNs !== after.mtimeNs ||
      first.ctimeNs !== after.ctimeNs || BigInt(data.length) !== after.size) throw Error('changed file');
  return data;
 } finally {
  await handle.close();
 }
}

async function inspectPngProgress(output) {
 const dir = join(output,'browser');
 if (!(await lstat(dir)).isDirectory()) throw Error('bad evidence directory');
 const bytes = await file(join(dir,'journey.json'),1048576), report = JSON.parse(bytes);
 const outcome = pngProgressOutcome(report);
 if (outcome === 'failed') throw Error('invalid journey');
 const artifacts = [];
 for (const [i,locale] of locales.entries()) {
  const observed = report[2*i].evidence;
  const files = [['pdf',observed.fixture.sha256],['zip',observed.success.sha256]];
  if (observed.phase === 'complete') files.push(['png',observed.screenshotSha256]);
  for (const [extension,hash] of files) {
   const path = join(dir,locale+'-png-progress.'+extension), got = digest(await file(path,16777216));
   if (got !== hash) throw Error('artifact mismatch');
   artifacts.push({path,sha256:got});
  }
 }
 return {pass:outcome === 'passed',outcome,artifacts,journeySha256:digest(bytes)};
}

export async function verifyPngTimingInconclusive(output,site,expected) {
 const receipt = JSON.parse(await file(join(output,'terminal.json'),131072));
 const evidence = await inspectPngProgress(output);
 if (!sha(expected?.sha256) || !sha(expected?.captureSha256) || receipt.site !== site ||
     receipt.identity?.sha256 !== expected.sha256 || receipt.identity?.captureSha256 !== expected.captureSha256 ||
     receipt.error !== '' || receipt.childExit !== 1 || receipt.pass !== false || receipt.outcome !== 'inconclusive' ||
     evidence.outcome !== 'inconclusive' || !same(receipt.evidence,evidence)) throw Error('PNG timing outcome did not reconcile');
 return evidence;
}

export async function publishPngProgress({output,site,code,expected,verify}) {
 let evidence;
 try {
  evidence = await inspectPngProgress(output);
 } catch(e) {
  evidence = {pass:false,outcome:'failed',reason:String(e).slice(0,200)};
 }
 let identity = null, error = '';
 try {
  identity = await verify();
  if (!sha(expected?.sha256) || !sha(expected?.captureSha256) ||
      identity?.sha256 !== expected.sha256 || identity?.captureSha256 !== expected.captureSha256) throw Error('seal mismatch');
 } catch(e) {
  error = String(e);
 }
 const outcome = !error && ((code === 0 && evidence.outcome === 'passed') || (code === 1 && evidence.outcome === 'inconclusive'))
   ? evidence.outcome : 'failed';
 const result = {site,identity,childExit:code,evidence,error,outcome,pass:outcome === 'passed'};
 await writeFile(join(output,'terminal.json'),JSON.stringify(result,null,2)+'\n',{flag:'wx'});
 return result;
}
