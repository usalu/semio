"""🧪️ Runs relock.py over a copy of tests/fixture; Cargo itself is the third-party judge of every expected lock. `python3 -I test_relock.py`."""
import hashlib, json, os, shutil, signal, subprocess, sys, tempfile, time, unittest

HERE = os.path.dirname(os.path.realpath(__file__))
TOOL = os.path.join(os.path.dirname(HERE), 'relock.py')
REPOSITORY = os.path.dirname(TOOL)
while not os.path.exists(os.path.join(REPOSITORY, 'rust-toolchain.toml')):
    REPOSITORY = os.path.dirname(REPOSITORY)
sys.path.insert(0, os.path.dirname(TOOL))
import relock

with open(os.path.join(HERE, 'cases.json'), encoding='utf8') as file:
    CASES = json.load(file)


def text(*path):
    with open(os.path.join(*path), encoding='utf8') as file:
        return file.read()


class Fixture(unittest.TestCase):
    def setUp(self):
        self.folder = os.path.realpath(tempfile.mkdtemp(prefix='relock-test-'))
        self.addCleanup(shutil.rmtree, self.folder)
        self.root, self.state, self.out = (os.path.join(self.folder, n) for n in ('root', 'state', 'out'))
        shutil.copytree(os.path.join(HERE, 'fixture'), self.root)
        shutil.copy(os.path.join(REPOSITORY, 'rust-toolchain.toml'), self.root)
        os.makedirs(os.path.join(self.folder, 'seed', 'registry', 'index'))
        code, report = self.relock()
        self.assertEqual((code, report['judged'], report['stages']), (0, 3, []), report)

    def command(self, *arguments):
        return [sys.executable, '-I', TOOL, '--language=en', '--root=' + self.root, '--state=' + self.state, '--out=' + self.out, '--registry=' + os.path.join(self.folder, 'seed'), '--min-free=0', '--quiet-seconds=0', *arguments]

    def relock(self, *arguments):
        result = subprocess.run(self.command(*arguments), stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, timeout=300)
        self.assertTrue(result.stdout, result.stderr)
        return result.returncode, json.loads(result.stdout.splitlines()[-1])

    def edit(self, path, old, new):
        full = os.path.join(self.root, path)
        content = text(full)
        self.assertIn(old, content)
        with open(full, 'w', encoding='utf8') as file:
            file.write(content.replace(old, new, 1))

    def add(self):
        self.edit('lib/Cargo.toml', '[dependencies]\n', '[dependencies]\nbase = { path = "../base" }\n')

    def stages(self):
        found = {'plain': {}, 'removes': {}}
        for name in os.listdir(self.out) if os.path.isdir(self.out) else []:
            stage = json.loads(text(self.out, name, 'stage.json'))
            self.assertLessEqual(len(stage['title']), 200)
            self.assertEqual((stage['id'], stage['deletes']), (name, []))
            for path, sha in stage['bases'].items():
                with open(os.path.join(self.out, name, 'base', sha), 'rb') as file:
                    self.assertEqual(hashlib.sha256(file.read()).hexdigest(), sha)
                found['removes' if name.endswith('-removes-stage') else 'plain'][os.path.dirname(path)] = os.path.join(self.out, name)
        return found

    def hook(self, body):
        """🪝️ A stand-in for cargo that does `body` once, then runs the real one."""
        real = relock.Cargo(self.root, self.folder, self.folder, None).cargo
        path, marker = os.path.join(self.folder, 'cargo-hook'), os.path.join(self.folder, 'hooked')
        with open(path, 'w', encoding='utf8') as file:
            file.write(f'#!{sys.executable}\nimport os, sys, time\ntry:\n    os.close(os.open({marker!r}, os.O_CREAT | os.O_EXCL))\nexcept FileExistsError:\n    pass\nelse:\n    {body}\nos.execv({real!r}, [{real!r}, *sys.argv[1:]])\n')
        os.chmod(path, 0o755)
        return '--cargo=' + path, marker


class Cases(Fixture):
    def test_the_base_locks_fit(self):
        code, report = self.relock('--all')
        self.assertEqual((code, report['fits'], report['judged'], report['stages']), (0, 3, 3, []), report)

    def run_case(self, case):
        for edit in case['edits']:
            self.edit(*edit)
        before = {w: text(self.root, w, 'Cargo.lock') for w in ('app', 'tool')}
        code, report = self.relock(*case.get('arguments', []))
        self.assertEqual(code, case['exit'], report)
        self.assertEqual(sorted(report['left_out']), sorted(case['left']), report)
        for workspace, reason in case['left'].items():
            self.assertIn(reason, report['left_out'][workspace])
        stages = self.stages()
        for kind in ('plain', 'removes'):
            self.assertEqual(sorted(stages[kind]), case[kind], report)
            for workspace, stage in stages[kind].items():
                self.assertEqual(text(stage, 'tree', workspace, 'Cargo.lock'), text(HERE, 'expected', case['expected'], workspace, 'Cargo.lock'))
        for workspace, members in case.get('missing', {}).items():
            self.assertEqual(report['shorter'][workspace], members)
            self.assertEqual(json.loads(text(stages['removes'][workspace], 'missing-members.json')), {workspace: members})
        self.assertEqual(before, {w: text(self.root, w, 'Cargo.lock') for w in before}, 'the live tree changed')


class Running(Fixture):
    def test_a_staged_lock_is_not_staged_twice_and_a_failed_one_is_tried_again(self):
        self.add()
        self.assertEqual(self.relock()[0], 0)
        code, report = self.relock()
        self.assertEqual((code, report['judged'], report['waiting'], report['stages']), (0, 0, 2, []), report)
        self.edit('app/shell/Cargo.toml', ', features = ["more"]', '')
        for _ in range(2):
            code, report = self.relock()
            self.assertEqual((code, sorted(report['left_out'])), (3, ['app']), report)

    def test_the_young_manifest_is_used_later(self):
        self.add()
        self.assertEqual(self.relock('--quiet-seconds=300')[0], 3)
        code, report = self.relock()
        self.assertEqual((code, sorted(self.stages()['plain'])), (0, ['app', 'tool']), report)

    def test_a_fresh_list_built_after_a_change_finds_the_outdated_locks(self):
        self.add()
        shutil.rmtree(self.state)
        code, report = self.relock()
        self.assertEqual((code, report['judged'], sorted(self.stages()['plain'])), (0, 3, ['app', 'tool']), report)

    def test_a_fresh_list_that_began_with_one_manifest_still_sweeps(self):
        shutil.rmtree(self.state)
        report = self.relock('--manifest=core/Cargo.toml')[1]
        self.assertEqual(report['judged'], 1, report)
        report = self.relock()[1]
        self.assertEqual(report['judged'] + report['remembered'], 3, report)
        self.assertEqual(self.relock()[1]['judged'], 0)

    def test_two_manifests_in_one_run_judge_each_lock_once(self):
        self.add()
        self.edit('util/Cargo.toml', '[lib]', '[dependencies]\nbase = { path = "../base" }\n\n[lib]')
        shutil.rmtree(self.state)
        code, report = self.relock('--manifest=lib/Cargo.toml', '--manifest=util/Cargo.toml')
        self.assertEqual((code, report['judged'], report['fits'], sorted(self.stages()['plain'])), (0, 2, 2, ['app', 'tool']), report)

    def test_a_lock_renewed_elsewhere_counts_as_done(self):
        self.add()
        shutil.copy(os.path.join(HERE, 'expected', 'added', 'app', 'Cargo.lock'), os.path.join(self.root, 'app'))
        code, report = self.relock()
        self.assertEqual((code, report['done'], report['judged'], sorted(self.stages()['plain'])), (0, 1, 1, ['tool']), report)

    def test_the_full_proposal_follows_a_refused_one_line_change(self):
        self.add()
        self.edit('util/Cargo.toml', '[lib]', '[dependencies]\nbase = { path = "../base" }\n\n[lib]')
        shutil.rmtree(self.state)
        code, report = self.relock('--manifest=lib/Cargo.toml')
        self.assertEqual((code, report['fits'], sorted(self.stages()['plain'])), (0, 2, ['app', 'tool']), report)
        for stage in self.stages()['plain'].values():
            for workspace in ('app', 'tool'):
                self.assertIn('name = "util"\nversion = "0.1.0"\ndependencies = [\n "base",\n]', text(stage, 'tree', workspace, 'Cargo.lock'))

    def lacking(self, registries):
        """🕳️ A cargo whose first `registries` indexes lack a package that only `app` needs."""
        self.add()
        real = relock.Cargo(self.root, self.folder, self.folder, None).cargo
        path = os.path.join(self.folder, 'cargo-lacking')
        with open(path, 'w', encoding='utf8') as file:
            file.write(f'#!{sys.executable}\nimport os, sys\nif int(os.path.basename(os.path.dirname(os.environ["CARGO_HOME"]))) < {registries} and "app/Cargo.toml" in sys.argv:\n    sys.exit("error: no matching package named `gone` found")\nos.execv({real!r}, [{real!r}, *sys.argv[1:]])\n')
        os.chmod(path, 0o755)
        second = os.path.join(self.folder, 'second')
        os.makedirs(os.path.join(second, 'registry', 'index'))
        return self.relock('--cargo=' + path, '--registry=' + second), second

    def test_the_second_registry_judges_what_the_first_lacks(self):
        (code, report), second = self.lacking(1)
        self.assertEqual((code, report['fits'], report['registries'][second]), (0, 2, 1), report)

    def test_a_package_missing_everywhere_is_unknown_and_named(self):
        (code, report), _ = self.lacking(2)
        self.assertEqual((code, report['unknown'], sorted(self.stages()['plain'])), (3, 1, ['tool']), report)
        self.assertIn('gone', report['left_out']['app'])

    def test_a_staged_lock_from_a_sweep_is_followed_until_it_lands(self):
        self.add()
        shutil.rmtree(self.state)
        self.relock()
        code, report = self.relock()
        self.assertEqual((code, report['judged'], report['waiting'], report['stages']), (0, 0, 2, []), report)
        shutil.rmtree(self.out)
        code, report = self.relock()
        self.assertEqual((code, report['judged'], report['remembered'], sorted(self.stages()['plain'])), (0, 0, 2, ['app', 'tool']), report)

    def moving(self, path, addition, *arguments):
        """🏃️ Adds the base dependency, then changes `path` while Cargo judges."""
        self.add()
        full = os.path.join(self.root, path)
        cargo, _ = self.hook(f'text = open({full!r}).read(); open({full!r}, "w").write({addition})')
        return self.relock(cargo, *arguments)

    def test_a_live_lock_moved_during_the_run(self):
        code, report = self.moving('app/Cargo.lock', 'text + "\\n# moved\\n"')
        self.assertEqual((code, sorted(report['left_out']), sorted(self.stages()['plain'])), (3, ['app'], ['tool']), report)
        self.assertIn('live lock moved', report['left_out']['app'])

    def test_a_manifest_moved_without_effect_is_not_needed_again(self):
        code, report = self.moving('app/shell/Cargo.toml', 'text + "\\n# moved\\n"')
        self.assertEqual((code, report['left_out'], report['again'], sorted(self.stages()['plain'])), (0, {}, [], ['app', 'tool']), report)
        code, report = self.relock()
        self.assertEqual((code, report['judged'], report['waiting'], report['stages']), (0, 0, 2, []), report)

    def test_a_manifest_moved_with_effect_still_lands_and_is_judged_again(self):
        code, report = self.moving('app/shell/Cargo.toml', 'text + "util = { path = \\"../../util\\" }\\n"')
        self.assertEqual((code, report['left_out'], report['again'], sorted(self.stages()['plain'])), (0, {}, ['app'], ['app', 'tool']), report)
        for stage in self.stages()['plain'].values():
            self.assertEqual(text(stage, 'tree', 'app', 'Cargo.lock'), text(HERE, 'expected', 'added', 'app', 'Cargo.lock'))
        shutil.copy(os.path.join(HERE, 'expected', 'added', 'app', 'Cargo.lock'), os.path.join(self.root, 'app'))
        code, report = self.relock()
        self.assertEqual((code, report['judged'], report['fits']), (0, 1, 1), report)

    def test_a_member_list_that_shrinks_during_the_run_is_left_out(self):
        code, report = self.moving('tool/Cargo.toml', 'text.replace(\', "gadget"\', "")')
        self.assertEqual((code, sorted(report['left_out']), sorted(self.stages()['plain'])), (3, ['tool'], ['app']), report)
        self.assertIn('became shorter', report['left_out']['tool'])

    def test_proven_locks_outlive_a_stage_that_cannot_be_written(self):
        self.add()
        with open(self.out, 'w', encoding='utf8') as file:
            file.write('not a folder')
        code, report = self.relock()
        self.assertEqual((code, report['judged']), (1, 2), report)
        proven = [n for n in os.listdir(os.path.join(self.state, 'proven')) if n.endswith('.lock')]
        self.assertGreaterEqual(len(proven), 2)
        os.remove(self.out)
        code, report = self.relock()
        self.assertEqual((code, report['judged'], report['remembered'], sorted(self.stages()['plain'])), (0, 0, 2, ['app', 'tool']), report)

    def test_what_was_refused_is_not_asked_again_until_something_changes(self):
        self.edit('app/shell/Cargo.toml', ', features = ["more"]', '')
        self.assertEqual(self.relock()[0], 3)
        code, report = self.relock()
        self.assertEqual((code, report['judged'], report['remembered'], sorted(report['left_out'])), (3, 0, 1, ['app']), report)
        code, report = self.relock('--all')
        self.assertEqual((code, report['judged'], report['remembered']), (3, 3, 0), report)

    def test_a_development_dependency_cycle_ends(self):
        self.edit('tool/gadget/Cargo.toml', '[lib]', '[dev-dependencies]\ncli = { path = "../cli" }\n\n[lib]')
        code, report = self.relock()
        self.assertEqual((code, sorted(self.stages()['plain'])), (0, ['tool']), report)

    def test_second_run_at_the_same_time_and_cancel(self):
        self.add()
        cargo, marker = self.hook('time.sleep(60)')
        first = subprocess.Popen(self.command(cargo), stdout=subprocess.PIPE, text=True)
        while not os.path.exists(marker):
            self.assertIsNone(first.poll())
            time.sleep(0.05)
        self.assertEqual(self.relock(), (4, {'error': 'already running'}))
        started = time.monotonic()
        first.send_signal(signal.SIGTERM)
        output = first.communicate(timeout=30)[0]
        self.assertLess(time.monotonic() - started, 10)
        self.assertEqual((first.returncode, json.loads(output.splitlines()[-1])['error']), (1, 'cancelled'), output)
        self.assertEqual(self.stages(), {'plain': {}, 'removes': {}})
        self.assertFalse(os.path.exists(os.path.join(self.state, 'partial')))
        for workspace in ('app', 'tool'):
            self.assertEqual(text(self.state, 'tree', workspace, 'Cargo.lock'), text(self.root, workspace, 'Cargo.lock'))
        code, report = self.relock()
        self.assertEqual((code, sorted(self.stages()['plain'])), (0, ['app', 'tool']), report)


for number, case in enumerate(CASES):
    setattr(Cases, f'test_case_{number}_{case["name"].replace(" ", "_")}', lambda self, case=case: self.run_case(case))

if __name__ == '__main__':
    unittest.main()
