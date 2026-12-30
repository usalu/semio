import {createHash} from 'node:crypto';
import {lstat, readFile, writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {validateJobEvidence} from './acceptance-evidence.mjs';
import {startupRequestDetail} from './startup-request-detail.mjs';

const startupJob = {name: 'startup', script: 'sweep-startup-transfer.ts', args: []};
const sha = value => typeof value === 'string' && /^[a-f0-9]{64}$/u.test(value);
const digest = value => createHash('sha256').update(value).digest('hex');

export function validStartup(report) {
  try {
    if (!validateJobEvidence(startupJob, report).pass) return false;
    const evidence = report[0].evidence;
    if (!Number.isSafeInteger(evidence.fixture?.bytes) || evidence.fixture.bytes <= 0 ||
        !sha(evidence.fixture.sha256)) return false;
    for (const phase of ['boot', 'opened']) {
      const capture = evidence[phase];
      if (capture.dropped !== 0 || !Array.isArray(capture.errors) || capture.errors.length ||
          !Number.isInteger(capture.workerLanes) || capture.workerLanes < 1 ||
          !Number.isSafeInteger(capture.totals.wireBytes) || capture.totals.wireBytes < 0 ||
          JSON.stringify(startupRequestDetail(capture)) !== JSON.stringify(evidence[phase + 'Detail'])) return false;
    }
    return true;
  } catch {
    return false;
  }
}

export async function publishStartupTerminal({output, site, code, expected, verify}) {
  let evidence = {pass: false, reason: 'missing'};
  let identity = null;
  let error = '';
  try {
    const browser = join(output, 'browser');
    for (const directory of [output, browser]) {
      if (!(await lstat(directory)).isDirectory()) throw Error('directory');
    }
    const filename = join(browser, 'journey.json');
    const reportStat = await lstat(filename);
    if (!reportStat.isFile() || reportStat.size > 4194304) throw Error('report');
    const body = await readFile(filename);
    if (body.length > 4194304) throw Error('report cap');
    const report = JSON.parse(body);
    if (!validStartup(report)) throw Error('invalid startup report');
    const measured = report[0].evidence;
    const fixturePath = process.env.STARTUP_FIXTURE_PATH;
    if (!fixturePath) throw Error('fixture path missing');
    const fixtureStat = await lstat(fixturePath);
    if (!fixtureStat.isFile() || fixtureStat.size > 16777216) throw Error('fixture');
    const bytes = await readFile(fixturePath);
    const fixtureSha256 = digest(bytes);
    if (fixtureSha256 !== measured.fixture.sha256 || bytes.length !== measured.fixture.bytes) throw Error('fixture mismatch');
    evidence = {
      pass: true,
      journeySha256: digest(body),
      fixtureSha256,
      fixtureBytes: bytes.length,
      descriptorPairs: {boot: measured.bootDetail.descriptorPairs.length, opened: measured.openedDetail.descriptorPairs.length},
    };
  } catch (failure) {
    evidence = {pass: false, reason: String(failure).slice(0, 200)};
  }
  try {
    identity = await verify();
    if (!sha(expected?.sha256) || !sha(expected?.captureSha256) || identity?.sha256 !== expected.sha256 ||
        identity?.captureSha256 !== expected.captureSha256) throw Error('seal mismatch');
  } catch (failure) {
    error = String(failure);
  }
  const result = {site, identity, childExit: code, evidence, error, pass: code === 0 && evidence.pass && !error};
  await writeFile(join(output, 'terminal.json'), JSON.stringify(result, null, 2) + '\n', {flag: 'wx'});
  return result;
}
