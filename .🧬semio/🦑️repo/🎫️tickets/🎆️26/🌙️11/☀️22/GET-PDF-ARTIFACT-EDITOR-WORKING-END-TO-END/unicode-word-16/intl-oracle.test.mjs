import { compareWordBreakTest } from './intl-oracle.mjs';

const sample = [
  '÷ 0061 × 0062 ÷',
  '÷ 0061 × 0308 × 0062 ÷',
  '÷ 1F1E8 × 1F1ED ÷',
  '÷ 0061 ÷ 0020 ÷ 0062 ÷',
].join('\n');
const result = compareWordBreakTest(sample);
if (result.cases !== 4 || result.failures.length) throw new Error(JSON.stringify(result));
let rejected = false;
try { compareWordBreakTest('÷ 0061 ? 0062 ÷'); } catch { rejected = true; }
if (!rejected) throw new Error('Malformed boundary marker accepted');
