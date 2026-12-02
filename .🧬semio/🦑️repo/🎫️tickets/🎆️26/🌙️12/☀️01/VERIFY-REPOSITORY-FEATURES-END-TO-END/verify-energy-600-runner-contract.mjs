import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
import { join } from 'node:path';
const root = "/Users/ueli/Documents/semio";
const tests = join(root, '🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test');
const owner = join(root, '✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model');
const read = p => readFile(p, 'utf8');
const [selection, orchestration, execution, plan, adapter, feature, project, cargo] = await Promise.all([
  read(join(tests, '🔍️discovery/🎛️selection/🟦️.ts')),
  read(join(tests, '⚖️parity/📋️orchestration/🟦️.ts')),
  read(join(tests, '🏃️execution/🎬️scenario/🟦️.ts')),
  read(join(tests, '🎬️execution-plan/🟦️.ts')),
  read(join(owner, '🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏛️simulate-bestest-energyplus/🦀️.rs')),
  read(join(owner, '🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏛️simulate-bestest-energyplus/🥒️.feature')),
  read(join(owner, '📦️packages/🦀️rust/📋️project.json')),
  read(join(owner, '📦️packages/🦀️rust/Cargo.toml'))
]);
assert(!selection.includes('value("--scenario")'));
assert(orchestration.includes('executeOne(repoRoot, discovered, level, "subject", implementation,invocation,phaseControl)'));
assert(execution.includes('planExecution(repoRoot, discovered, level, role, implementation)'));
assert(plan.includes('scenarios: feature.scenarios.filter((scenario) => selectable.has(scenario.level))'));
assert(plan.includes('\u007c${level}|${role}|${implementation}'));
assert(adapter.includes('built.subject(&format!("annual-energy-{}", case.to_ascii_lowercase()), subject::annual_energy(case))'));
assert(adapter.includes('Verdict::relative("annual heating kWh"'));
assert(adapter.includes('Verdict::relative("annual cooling kWh"'));
assert(feature.includes('@id-annual-energy') && feature.includes('| 600 | 600  |'));
const targets = JSON.parse(project).targets;
assert(targets.test && targets['test-bestest-regenerate']);
assert(!Object.keys(targets).some(x => /bestest/.test(x) && x !== 'test-bestest-regenerate'));
assert(!cargo.includes('semio_repo_test_host') && !cargo.includes('semio-repo-test-host'));
console.log('PASS: case selection, plan flow, cache identity, adapter registration, annual metrics and owner target source contract');
