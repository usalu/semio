import assert from 'node:assert/strict';
import {test} from 'node:test';
import {createHash} from 'node:crypto';
import {spawnSync} from 'node:child_process';
import {mkdir, mkdtemp, readFile, rm, writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {formReviewLabel, labelPositions, publishLabelScope, validLabelScope} from './pdf-label-scope-evidence.mjs';
import labels from './thumbnail-page-label-cases.json' with {type:'json'};

const root = fileURLToPath(new URL('./🗑️generated/',import.meta.url));
const sha = value => createHash('sha256').update(value).digest('hex');
const identities = {sha256:'1'.repeat(64), captureSha256:'2'.repeat(64)};

test('accepts both verified physical fixtures and rejects lost page identity or a changed seal', async () => {
  const cases = [
    {id:'correct', pass:true},
    {id:'different-form-stream', pass:false, alter:report=>report[0].evidence.scope.formMark=[1,5]},
    {id:'missing-malformed-index-fixture', pass:false, alter:report=>delete report[2].evidence.labels.invalidIndices},
    {id:'wrong-logical-label', pass:false, alter:report=>report[2].evidence.labelRows.at(-1)[1]='Seite 20 / 20'},
    {id:'missing-form-review-notice', pass:false, alter:report=>delete report[2].evidence.formReview},
    {id:'hidden-second-page-missing-tag', pass:false, alter:report=>delete report[2].evidence.secondPageCovered},
    {id:'duplicate-missing-page', pass:false, alter:report=>report[0].evidence.duplicateFindings.pop()},
    {id:'duplicate-source-swap', pass:false, alter:report=>report[2].evidence.duplicate.sourceSha256='0'.repeat(64)},
    {id:'duplicate-alternative-missing', pass:false, alter:report=>delete report[2].evidence.duplicateAlternative},
    {id:'duplicate-wrong-page-keys', pass:false, alter:report=>report[0].evidence.duplicate.pageKeys=[0,1]},
    {id:'duplicate-physical-file-changed', pass:false, corruptDuplicate:true},
    {id:'duplicate-pixels-unproven', pass:false, alter:report=>report[0].evidence.duplicate.pixelsIdentical=false},
    {id:'changed-fixture-file', pass:false, corrupt:true},
    {id:'changed-candidate', pass:false, other:true},
  ];
  const output = await mkdtemp(join(root,'label-scope-test-'));
  try {
    async function fixture(script, file, ...args) {
      const fixturePath = join(output, file);
      const result = spawnSync(process.env.PDF_ACCEPTANCE_PYTHON ?? 'python3', [
        fileURLToPath(new URL(script, import.meta.url)), fixturePath, ...args,
      ], {encoding:'utf8'});
      assert.equal(result.status, 0, result.error?.message ?? result.stderr);
      return await readFile(fixturePath);
    }
    const labelPdf = await fixture('thumbnail-page-label-oracle.py', 'labels.pdf', '--malformed-indices');
    const scopePdf = await fixture('form-mcr-scope-fixture.py', 'scope.pdf');
    const duplicatePath = join(output, 'duplicate.pdf');
    const duplicateRun = spawnSync(process.env.PDF_ACCEPTANCE_PYTHON ?? 'python3', [fileURLToPath(new URL('pdf-label-scope-duplicate.py', import.meta.url)), join(output,'scope.pdf'), duplicatePath], {encoding:'utf8'});
    assert.equal(duplicateRun.status, 0, duplicateRun.error?.message ?? duplicateRun.stderr);
    const duplicatePdf = await readFile(duplicatePath);
    const duplicateProof = JSON.parse(duplicateRun.stdout.trim().split('\n').at(-1));
    for (const control of cases) {
      const run = join(output,control.id), browser = join(run,'browser');
      await mkdir(browser,{recursive:true});
      const report = [];
      for (const locale of ['en','de']) {
        await writeFile(join(browser,'page-labels-'+locale+'.pdf'), labelPdf);
        await writeFile(join(browser,'image-scope-duplicate-'+locale+'.pdf'), control.corruptDuplicate ? Buffer.from('changed') : duplicatePdf);
        await writeFile(join(browser,'image-scope-'+locale+'.pdf'), control.corrupt ? Buffer.from('changed') : scopePdf);
        const labelRows = labelPositions.map(page => [page, (locale === 'en' ? 'Page ' : 'Seite ') + (page + 1) + ' / 20 (80x120) · ' +
          (locale === 'en' ? 'Page label ' : 'Seitenbezeichnung ') + labels.expected[page]]);
        const evidence = {
          phase:'complete', duplicate:structuredClone(duplicateProof), duplicateAlternative:'Reusable blue and next-page green', duplicateFindings:[1,2].map(page => locale === 'en' ? 'Images without a figure tag on page ' + page + ': 1' : 'Bilder ohne Abbildungs-Tag auf Seite ' + page + ': 1'), alternative:'Reusable blue and next-page green', secondPageCovered:true, formReview:formReviewLabel(locale), labelRows,
          uncovered: locale === 'en' ? 'Images without a figure tag on page 1: 1' : 'Bilder ohne Abbildungs-Tag auf Seite 1: 1',
          labels:{sha256:sha(labelPdf),pages:20,pypdfExact:true,mupdfAgreed:12,labels:labels.expected,invalidIndices:[-1,4294967303]},
          scope:{sha256:sha(scopePdf),pages:2,images:4,formMark:[0,5],pageMark:[1,7],readers:['pypdf','pymupdf']},
        };
        report.push({step:locale+': logical labels and figure stream scope',pass:true,evidence},
          {step:locale+' label scope: no console errors beyond known noise',pass:true,evidence:{faults:[],intended:[]}});
      }
      control.alter?.(report);
      assert.equal(validLabelScope(report), !control.alter, control.id);
      await writeFile(join(browser,'journey.json'),JSON.stringify(report));
      const verify = async () => control.other ? {...identities,captureSha256:'3'.repeat(64)} : identities;
      const terminal = await publishLabelScope({output:run,site:output,code:0,expected:identities,verify});
      assert.equal(terminal.pass,control.pass,control.id);
    }
  } finally { await rm(output,{recursive:true}); }
});
