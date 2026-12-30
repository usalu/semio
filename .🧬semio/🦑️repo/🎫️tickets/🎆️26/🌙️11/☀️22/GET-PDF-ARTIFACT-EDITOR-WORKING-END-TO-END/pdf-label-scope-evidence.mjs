import {createHash} from 'node:crypto';
import {lstat, readFile, writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import labels from './thumbnail-page-label-cases.json' with {type:'json'};

export const labelPositions = [0,4,7,10,12,14,16,19];
const locales = ['en','de'];
export const formReviewLabel = locale => locale === 'en' ? "Images inside Form XObjects need a separate review." : "Bilder in Form-XObjects müssen separat geprüft werden.";
const sha = value => typeof value === 'string' && /^[a-f0-9]{64}$/u.test(value);
const digest = value => createHash('sha256').update(value).digest('hex');
const same = (left,right) => JSON.stringify(left) === JSON.stringify(right);

export function validLabelScope(report) {
  return Array.isArray(report) && report.length === 4 && locales.every((locale, index) => {
    const row = report[index * 2], evidence = row?.evidence, console = report[index * 2 + 1];
    if (row?.step !== locale + ': logical labels and figure stream scope' || row.pass !== true ||
        evidence?.phase !== 'complete' || evidence.error !== undefined ||
        evidence.alternative !== 'Reusable blue and next-page green' || evidence.secondPageCovered !== true || evidence.formReview !== formReviewLabel(locale) ||
        evidence.uncovered !== (locale === 'en' ? 'Images without a figure tag on page 1: 1' : 'Bilder ohne Abbildungs-Tag auf Seite 1: 1')) return false;
    const fixture = evidence.labels, scope = evidence.scope, duplicate = evidence.duplicate;
    const expectedFindings = [1,2].map(page => locale === 'en' ? 'Images without a figure tag on page ' + page + ': 1' : 'Bilder ohne Abbildungs-Tag auf Seite ' + page + ': 1');
    if (evidence.duplicateAlternative !== evidence.alternative || !same(evidence.duplicateFindings, expectedFindings) ||
        !sha(duplicate?.sha256) || duplicate.sha256 === scope?.sha256 || duplicate.sourceSha256 !== scope?.sha256 ||
        !same(duplicate.pageKeys,[0,0]) || duplicate.mcrPreserved !== true || duplicate.pixelsIdentical !== true || !same(duplicate.readers,['pypdf','pymupdf'])) return false;
    if (!sha(fixture?.sha256) || fixture.pages !== 20 || fixture.pypdfExact !== true ||
        !Number.isInteger(fixture.mupdfAgreed) || fixture.mupdfAgreed < 12 || fixture.mupdfAgreed > 20 ||
        !same(fixture.labels, labels.expected) || !same(fixture.invalidIndices, [-1,4294967303]) ||
        !sha(scope?.sha256) || scope.pages !== 2 || scope.images !== 4 ||
        !same(scope.formMark,[0,5]) || !same(scope.pageMark,[1,7]) ||
        !same(scope.readers,['pypdf','pymupdf'])) return false;
    const rows = evidence.labelRows;
    if (!Array.isArray(rows) || rows.length !== labelPositions.length || !labelPositions.every((page,i) => {
      const row = rows[i];
      const physical = (locale === 'en' ? 'Page ' : 'Seite ') + (page + 1) + ' / 20';
      const logical = ' · ' + (locale === 'en' ? 'Page label ' : 'Seitenbezeichnung ') + labels.expected[page];
      return row?.[0] === page && typeof row[1] === 'string' && row[1].length <= 512 &&
        row[1].startsWith(physical) && row[1].includes(logical);
    })) return false;
    return console?.step === locale + ' label scope: no console errors beyond known noise' &&
      console.pass === true && same(console.evidence?.faults,[]) && same(console.evidence?.intended,[]);
  });
}

async function readRegular(path,limit) {
  const stat = await lstat(path);
  if (!stat.isFile() || stat.size > limit) throw Error('missing or oversized evidence');
  const bytes = await readFile(path);
  if (bytes.length > limit) throw Error('oversized evidence');
  return bytes;
}

export async function publishLabelScope({output,site,code,expected,verify}) {
  let evidence, identity = null, error = '';
  try {
    const browser = join(output, 'browser');
    if (!(await lstat(output)).isDirectory() || !(await lstat(browser)).isDirectory()) throw Error('evidence directory');
    const journey = await readRegular(join(browser, 'journey.json'), 1048576);
    const report = JSON.parse(journey);
    if (!validLabelScope(report)) throw Error('invalid label and scope journey');
    const artifacts = [];
    for (const [index,locale] of locales.entries()) {
      const observation = report[index * 2].evidence;
      for (const [prefix,fixture] of [['page-labels-',observation.labels],['image-scope-',observation.scope],['image-scope-duplicate-',observation.duplicate]]) {
        const path = join(browser, prefix + locale + '.pdf');
        const sha256 = digest(await readRegular(path,16777216));
        if (sha256 !== fixture.sha256) throw Error('changed fixture');
        artifacts.push({path,sha256});
      }
    }
    evidence = {pass:true, artifacts, journeySha256:digest(journey)};
  } catch (failure) {
    evidence = {pass:false, reason:String(failure).slice(0,200)};
  }
  try {
    identity = await verify();
    if (!sha(expected?.sha256) || !sha(expected?.captureSha256) || identity?.sha256 !== expected.sha256 ||
        identity?.captureSha256 !== expected.captureSha256) throw Error('seal mismatch');
  } catch (failure) {
    error = String(failure);
  }
  const terminal = {site, identity, childExit:code, evidence, error, pass:code === 0 && evidence.pass && !error};
  await writeFile(join(output,'terminal.json'), JSON.stringify(terminal,null,2) + '\n', {flag:'wx'});
  return terminal;
}
