"""🧪️ Tests of pause-trial.py on made-up folders only (`python3 -I -B pause-trial-test.py <scratch folder>`)."""
import hashlib
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import time
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "pause-trial.py")
REPOSITORY = HERE.split(os.sep + ".🧬semio" + os.sep)[0]
FIXTURE = os.path.join(REPOSITORY, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary/🧪️tests/🧫️fixtures/🔣️.json")
SCRATCH = os.path.abspath(sys.argv.pop(1))
specification = importlib.util.spec_from_file_location("pause_trial", SCRIPT)
tool = importlib.util.module_from_spec(specification)
specification.loader.exec_module(tool)

IGNORE = ".cache\nnode_modules\n*.log\n.tmp*\n!**/🧫️fixtures/**\n"
SLACK = 0.1
LOAD = """
import importlib.util, os, sys
spec = importlib.util.spec_from_file_location("p", sys.argv[1]); p = importlib.util.module_from_spec(spec); spec.loader.exec_module(p)
p.SLACK_NS = int(float(os.environ["PAUSE_SLACK"]) * 1e9)
real_clock = p.clock
def clock():
    now = real_clock()
    now["wallNs"] += int(os.environ.get("PAUSE_WALL_SHIFT", "0")) * 1_000_000_000
    now["boot"] = os.environ.get("PAUSE_BOOT", now["boot"])
    return now
p.clock = clock
"""
RUN = LOAD + "sys.exit(p.main(sys.argv[2:]))\n"
CRASH = LOAD + """
real, left = os.replace, [int(sys.argv[2])]
def replace(source, target):
    if "/.cache/f/tmp/" in source:
        if left[0] == 0:
            os._exit(70)
        left[0] -= 1
    real(source, target)
os.replace = replace
sys.exit(p.main(sys.argv[3:]))
"""


def put(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)


def text(path):
    with open(path, encoding="utf-8") as handle:
        return handle.read()


def sha(value):
    return hashlib.sha256(value.encode()).hexdigest()


class Box(unittest.TestCase):
    def setUp(self):
        self.box = os.path.join(SCRATCH, self.id().split(".")[-1])
        shutil.rmtree(self.box, ignore_errors=True)
        self.root, self.state, self.stage, self.hub = (os.path.join(self.box, name) for name in ("root", "state", "stage", "hub"))
        for base in (self.root, self.hub):
            put(f"{base}/.gitignore", IGNORE)
            put(f"{base}/src/a.mjs", "a old\n")
            put(f"{base}/src/gone.mjs", "gone old\n")
            put(f"{base}/other.txt", "other\n")
            put(f"{base}/.git/HEAD", "ref: refs/heads/main\n")
        put(f"{self.root}/node_modules/x.js", "local\n")
        put(f"{self.root}/run.log", "local\n")
        os.chmod(f"{self.root}/src/a.mjs", 0o755)
        os.chmod(f"{self.hub}/src/a.mjs", 0o755)
        os.utime(f"{self.root}/src/a.mjs", ns=(1_000_000_000_000_000_000, 1_000_000_000_000_000_000))
        self.entry, self.store, self.backup = (os.path.join(self.box, name) for name in ("entry", "store", "backup.json"))
        self.machine("g1-m07")
        put(f"{self.hub}/.cache/f/machine.json", json.dumps({"originId": "g1-server"}))
        put(f"{self.entry}/native/repo", "binary\n")
        put(f"{self.entry}/state.json", json.dumps({"child": {"native": True}}))
        os.makedirs(f"{self.store}/v1/bootstrap/code")
        self.health(None)
        put(self.backup, json.dumps({"version": 1, "originId": "g1-m07", "complete": True, "compared": True}))
        put(f"{self.stage}/stage.json", json.dumps({"bases": {"src/a.mjs": sha("a old\n"), "src/gone.mjs": sha("gone old\n"), "src/new/b.mjs": None}, "deletes": ["src/gone.mjs"]}))
        put(f"{self.stage}/tree/src/a.mjs", "a new\n")
        put(f"{self.stage}/tree/src/new/b.mjs", "b new\n")
        self.list, self.want, self.stage_want, self.first = (os.path.join(self.box, name) for name in ("answer.jsonl", "wanted.jsonl", "stage-wanted.jsonl", "stage-answer.jsonl"))
        self.step("state")
        self.settle()
        self.pause()

    def settle(self):
        """Lets the file times of everything made so far fall behind the look-back of the mark."""
        time.sleep(SLACK * 3)

    def machine(self, origin):
        put(f"{self.root}/.cache/f/machine.json", json.dumps({"originId": origin}))

    def pause(self, value='{"version":1,"enabled":false,"intent":"deliberate"}'):
        put(f"{self.root}/.cache/f/sync.json", value)

    def health(self, reason, age=0):
        put(f"{self.store}/v1/origins/g1-m07/attest.json", json.dumps({"wallMs": int((time.time() - age) * 1000), "publishGround": reason or "ok"}))

    def run_tool(self, *arguments, code, **environment):
        done = subprocess.run([sys.executable, "-I", "-B", "-c", RUN, SCRIPT, *arguments], capture_output=True, text=True, timeout=60, env=dict(os.environ, PAUSE_SLACK=str(SLACK), **environment))
        self.assertEqual(done.returncode, code, done.stdout + done.stderr)
        return done.stdout + done.stderr

    def step(self, command, *extra, code=0, **environment):
        if command == "put" and "--backup" not in extra:
            extra = (*extra, "--backup", self.backup)
        return self.run_tool(command, "--root", self.root, "--state", self.state, "--entry", self.entry, "--store", self.store, *extra, code=code, **environment)

    def answer(self, paths=None, out=None):
        self.run_tool("list", "--root", self.hub, "--paths", paths or self.want, "--out", out or self.list, code=0)

    def ask(self, *extra):
        output = self.step("wanted", "--out", self.want, *extra)
        self.answer()
        return output

    def compare(self, *extra, code=0, **environment):
        return self.step("compare", "--hub", self.list, *extra, code=code, **environment)

    def judge(self, *extra, code=0):
        self.ask()
        return self.compare(*extra, code=code)

    def before(self, code=0, hub=True):
        if hub:
            self.run_tool("wanted", "--root", self.root, "--stage", self.stage, "--out", self.stage_want, code=0)
            self.answer(self.stage_want, self.first)
        return self.step("before", "--stage", self.stage, *(("--hub", self.first) if hub else ()), code=code)

    def files(self):
        found = {}
        for folder, _, names in os.walk(self.root):
            for name in names:
                path = os.path.join(folder, name)
                if "/.cache/f/tmp" not in path:
                    found[os.path.relpath(path, self.root)] = (text(path), os.stat(path).st_mode, os.stat(path).st_mtime_ns)
        return found


class Way(Box):
    def test_whole_way_and_back(self):
        start = self.files()
        self.before()
        self.assertEqual(self.files(), start)
        self.step("put")
        self.assertEqual(text(f"{self.root}/src/a.mjs"), "a new\n")
        self.assertEqual(os.stat(f"{self.root}/src/a.mjs").st_mode & 0o111, 0o111)
        self.assertFalse(os.path.exists(f"{self.root}/src/gone.mjs"))
        self.assertIn("not put back: src/a.mjs", self.judge(code=1))
        self.step("put")
        self.step("back")
        self.assertEqual(self.files(), start)
        self.assertFalse(os.path.exists(f"{self.root}/src/new"))
        self.assertIn("MAY", self.judge())
        self.assertEqual(text(f"{self.root}/.cache/f/sync.json"), '{"version":1,"enabled":false,"intent":"deliberate"}')

    def test_hub_only_changes_of_stage_paths_and_new_hub_files_are_told_apart(self):
        self.before()
        self.step("put")
        self.step("back")
        put(f"{self.hub}/src/a.mjs", "a hub\n")
        put(f"{self.hub}/src/added-by-hub.mjs", "hub\n")
        output = self.judge(code=1)
        self.assertIn("CHANGED ON THE HUB ONLY", output)
        self.assertNotIn("DIFFERS HERE", output)
        self.assertIn("MAY", self.compare("--hub-moved-ok"))

    def test_without_the_stage_answer_a_hub_change_is_a_difference(self):
        self.before(hub=False)
        put(f"{self.hub}/src/a.mjs", "a hub\n")
        self.assertIn("DIFFERS HERE", self.judge(code=1))
        self.assertIn("needs the hub's answer", self.compare("--hub-moved-ok", code=2))

    def test_only_what_changed_and_the_stage_paths_are_asked(self):
        self.before()
        put(f"{self.root}/mine.txt", "work\n")
        output = self.ask()
        self.assertEqual(sorted(tool.read_list(self.want)[1]), ["/", "mine.txt", "src/a.mjs", "src/gone.mjs", "src/new/b.mjs"], output)


class Found(Box):
    """What `wanted` and `compare` find by the file times since the mark."""

    def setUp(self):
        super().setUp()
        self.before()

    def both(self, path, value):
        put(f"{self.root}/{path}", value)
        put(f"{self.hub}/{path}", value)

    def earlier(self, *paths):
        for path, value in paths:
            self.both(path, value)
        os.remove(f"{self.root}/.cache/f/sync.json")
        os.remove(f"{self.state}/manifest.json")
        self.settle()
        self.pause()
        self.before()

    def test_changed_file_with_an_old_time_is_found_by_its_status_change(self):
        put(f"{self.box}/copy", "copied over\n")
        os.utime(f"{self.box}/copy", ns=(10**18, 10**18))
        shutil.copy2(f"{self.box}/copy", f"{self.root}/other.txt")
        self.assertEqual(os.stat(f"{self.root}/other.txt").st_mtime_ns, 10**18)
        self.assertIn("differs: other.txt", self.judge("--hub-moved-ok", code=1))

    def test_deleted_file(self):
        os.remove(f"{self.root}/other.txt")
        self.assertIn("only on the hub: other.txt", self.judge("--hub-moved-ok", code=1))

    def test_deleted_file_deep_down_and_deleted_folder(self):
        self.earlier(("d/e/f.txt", "f\n"), ("d/e/g.txt", "g\n"), ("x/y/z.txt", "z\n"))
        os.remove(f"{self.root}/d/e/f.txt")
        shutil.rmtree(f"{self.root}/x/y")
        output = self.judge(code=1)
        self.assertIn("only on the hub: d/e/f.txt", output)
        self.assertIn("only on the hub: x/y/", output)

    def test_added_file_and_folder(self):
        put(f"{self.root}/src/mine.txt", "work\n")
        put(f"{self.root}/fresh/deep/mine.txt", "work\n")
        output = self.judge(code=1)
        for expected in ("only here: src/mine.txt", "only here: fresh/", "only here: fresh/deep/mine.txt", "STAY"):
            self.assertIn(expected, output)

    def test_renamed_file(self):
        os.rename(f"{self.root}/other.txt", f"{self.root}/moved.txt")
        output = self.judge(code=1)
        self.assertIn("only here: moved.txt", output)
        self.assertIn("only on the hub: other.txt", output)

    def test_folders_that_swapped_names_are_searched_to_their_leaves(self):
        self.earlier(("one/in/f.txt", "1\n"), ("two/in/f.txt", "2\n"))
        for source, target in (("one", "spare"), ("two", "one"), ("spare", "two")):
            os.rename(f"{self.root}/{source}", f"{self.root}/{target}")
        output = self.judge(code=1)
        self.assertIn("differs: one/in/f.txt", output)
        self.assertIn("differs: two/in/f.txt", output)

    def test_ignored_and_local_changes_are_not_reported(self):
        put(f"{self.root}/node_modules/x.js", "changed\n")
        put(f"{self.root}/node_modules/new.js", "new\n")
        put(f"{self.root}/run.log", "changed\n")
        put(f"{self.root}/src/other.log", "new\n")
        put(f"{self.root}/src/nested/.git/HEAD", "x\n")
        os.makedirs(f"{self.root}/src/empty")
        output = self.judge()
        self.assertIn("MAY", output)
        for unexpected in ("node_modules", ".log", "nested"):
            self.assertNotIn(unexpected, output + text(self.want))
        self.assertNotIn("empty", output)

    def test_change_in_the_same_second_as_the_mark(self):
        os.remove(f"{self.state}/manifest.json")
        put(f"{self.root}/other.txt", "just before\n")
        self.pause()
        put(f"{self.root}/src/just-after.txt", "after\n")
        self.before()
        output = self.judge(code=1)
        self.assertIn("differs: other.txt", output)
        self.assertIn("only here: src/just-after.txt", output)

    def test_mark_is_the_time_of_the_pause_although_before_runs_later(self):
        os.remove(f"{self.state}/manifest.json")
        self.pause()
        put(f"{self.root}/other.txt", "between pause and before\n")
        self.settle()
        self.before()
        self.assertIn("differs: other.txt", self.judge(code=1))

    def test_clock_set_back_is_an_error_and_not_a_miss(self):
        put(f"{self.root}/other.txt", "changed while the clock was wrong\n")
        self.settle()
        os.remove(f"{self.state}/manifest.json")
        self.pause()
        self.before()
        self.assertIn("MAY", self.judge())
        for command, extra in (("wanted", ("--out", self.want)), ("compare", ("--hub", self.list))):
            output = self.step(command, *extra, code=2, PAUSE_WALL_SHIFT="-3600")
            self.assertIn("set back", output)
            self.assertIn("--everything", output)
        self.ask("--everything")
        self.assertIn("differs: other.txt", self.compare("--everything", code=1, PAUSE_WALL_SHIFT="-3600"))

    def test_clock_set_forward_misses_nothing_and_passes(self):
        self.ask()
        self.assertIn("MAY", self.compare(PAUSE_WALL_SHIFT="3600"))

    def test_restarted_machine(self):
        self.assertIn("restarted", self.step("wanted", "--out", self.want, code=2, PAUSE_BOOT="another"))
        self.ask("--everything")
        self.assertIn("MAY", self.compare("--everything", PAUSE_BOOT="another"))

    def test_change_between_wanted_and_compare(self):
        self.ask()
        put(f"{self.root}/other.txt", "late\n")
        self.assertIn("changed since `wanted`", self.compare(code=2))

    def test_answer_to_other_paths_is_refused(self):
        self.ask()
        os.rename(self.list, f"{self.list}.old")
        put(f"{self.root}/mine.txt", "work\n")
        self.step("wanted", "--out", self.want)
        os.rename(f"{self.list}.old", self.list)
        self.assertIn("exactly the paths", self.compare(code=2))

    def test_hub_answers_only_asked_shared_paths(self):
        for path in ("../escape", ".cache/f/machine.json", "/etc/hosts"):
            tool.write_list(self.want, {path: {}}, "g1-m07")
            self.assertIn("unsafe asked path", self.run_tool("list", "--root", self.hub, "--paths", self.want, "--out", self.list, code=2))


class StateNote(Box):
    def resume(self):
        os.remove(f"{self.root}/.cache/f/sync.json")

    def test_as_noted_after_syncing_is_on_again(self):
        self.resume()
        self.assertIn("as noted: receiving on, publishing ok", self.step("state-compare"))

    def test_publishing_switched_off(self):
        self.resume()
        self.health("unsealed")
        output = self.step("state-compare", code=1)
        self.assertIn("publishing: noted 'ok', now 'off: unsealed'", output)
        self.assertIn("PAUSE syncing again", output)

    def test_still_paused_old_health_new_seal_new_binary_marker(self):
        self.assertIn("receiving: noted True, now False", self.step("state-compare", code=1))
        self.resume()
        self.health(None, age=3600)
        self.assertIn("no fresh attestation", self.step("state-compare", code=1))
        self.health(None)
        sha_of_binary = sha("binary\n")
        put(f"{self.store}/v1/bootstrap/code/aa/sealed.json", json.dumps({"files": [{"path": "bin/repo-darwin-aarch64", "sha256": sha_of_binary}]}))
        self.assertIn("sealInStore: noted False, now True", self.step("state-compare", code=1))
        put(f"{self.entry}/native/repo", "other binary\n")
        put(f"{self.root}/.cache/f/boot/rebaseline.json", "{}")
        output = self.step("state-compare", code=1)
        self.assertIn("nativeBinary", output)
        self.assertIn("changed: .cache/f/boot/rebaseline.json", output)

    def test_state_is_noted_once_and_before_the_pause(self):
        self.assertIn("never overwritten", self.step("state", code=2))
        os.remove(f"{self.state}/state-note.json")
        self.assertIn("BEFORE the pause", self.step("state", code=2))
        self.assertIn("run `state`", self.before(code=2))

    def test_missing_seal_is_warned(self):
        self.resume()
        os.remove(f"{self.state}/state-note.json")
        self.assertIn("WARNING", self.step("state"))
        os.remove(f"{self.state}/state-note.json")
        put(f"{self.store}/v1/bootstrap/code/aa/sealed.json", json.dumps({"files": [{"path": "bin/repo-darwin-aarch64", "sha256": sha("binary\n")}]}))
        self.assertNotIn("WARNING", self.step("state"))

    def test_machine_with_a_receive_only_marker_is_refused(self):
        self.resume()
        os.remove(f"{self.state}/state-note.json")
        put(f"{self.root}/.cache/f/boot/rebaseline.json", "{}")
        self.assertIn("receive-only marker", self.step("state", code=2))

    def test_machine_that_does_not_publish_or_has_no_native_daemon_is_refused(self):
        self.resume()
        os.remove(f"{self.state}/state-note.json")
        for reason, age, native in (("unsealed", 0, True), (None, 3600, True), (None, 0, False)):
            self.health(reason, age)
            put(f"{self.entry}/state.json", json.dumps({"child": {"native": native}}))
            self.assertIn("not a machine for this trial", self.step("state", code=2))
            self.assertFalse(os.path.exists(f"{self.state}/state-note.json"))


class Names(Box):
    PLAIN, MARKED = "src/\u2699.txt", "src/\u2699\ufe0f.txt"

    def rewrite(self, path, change):
        with open(path, "rb") as handle:
            data = handle.read()
        with open(path, "wb") as handle:
            handle.write(change(data))

    def test_damaged_hub_answer_is_refused_as_a_whole_and_names_the_first_path(self):
        self.before()
        put(f"{self.root}/other.txt", "edited\n")
        put(f"{self.root}/mine.txt", "work\n")
        put(f"{self.hub}/mine.txt", "work\n")
        self.ask()
        with open(self.list, "rb") as handle:
            good = handle.read()
        for change, expected in (
            (lambda data: data.replace(b'"p": "other.txt"', '"p": "oth\ufffdr.txt"'.encode()), "oth\ufffdr.txt"),
            (lambda data: data.replace(b'"p": "other.txt"', b'"p": "oth\xf0\x9f.txt"'), "damaged path, line"),
            (lambda data: data.replace(b'"other.txt": "file"', '"oth\ufffdr.txt": "file"'.encode()), "oth\ufffdr.txt"),
            (lambda data: data[:-40], "not whole"),
            (lambda data: data.replace(b'"p": "other.txt"', b'"p": "othex.txt"'), "checksum"),
            (lambda data: b"\n".join(data.split(b"\n")[:2] + data.split(b"\n")[3:]), "checksum"),
        ):
            with open(self.list, "wb") as handle:
                handle.write(change(good))
            output = self.compare(code=2)
            self.assertIn(expected, output)
            self.assertIn("Ask for the file again", output)
            self.assertNotIn("only here", output)

    def test_damaged_wanted_file_is_refused_on_the_hub(self):
        self.run_tool("wanted", "--root", self.root, "--stage", self.stage, "--out", self.want, code=0)
        self.rewrite(self.want, lambda data: data.replace(b"src/gone.mjs", b"src/gono.mjs"))
        self.assertIn("not whole", self.run_tool("list", "--root", self.hub, "--paths", self.want, "--out", self.list, code=2))
        self.assertFalse(os.path.exists(self.list))

    def test_damaged_stage_answer_stops_before(self):
        self.run_tool("wanted", "--root", self.root, "--stage", self.stage, "--out", self.want, code=0)
        self.answer()
        self.rewrite(self.list, lambda data: data.replace(b"src/gone.mjs", "src/g\ufffdne.mjs".encode()))
        self.assertIn("damaged name", self.step("before", "--stage", self.stage, "--hub", self.list, code=2))
        self.assertFalse(os.path.exists(f"{self.state}/manifest.json"))

    def test_damaged_saved_state_never_deletes_or_restores(self):
        self.before()
        self.step("put")
        start = self.files()
        manifest = text(f"{self.state}/manifest.json")
        for broken in (manifest.replace("src/gone.mjs", "src/g\ufffdne.mjs"), manifest.replace("src/gone.mjs", "src/gono.mjs"), manifest[:-30]):
            put(f"{self.state}/manifest.json", broken)
            for command in ("back", "put"):
                self.step(command, code=2)
            self.assertEqual(self.files(), start)
        put(f"{self.state}/manifest.json", manifest)
        self.step("back")
        self.ask()
        put(f"{self.state}/wanted.jsonl", text(f"{self.state}/wanted.jsonl").replace("src/a.mjs", "src/\ufffd.mjs"))
        self.assertIn("damaged", self.compare(code=2))

    def test_damaged_backup_record_or_list_stops_put(self):
        self.before()
        start = self.files()
        listed = os.path.join(self.box, "backup-list.txt")
        record = {"version": 1, "originId": "g1-m07", "complete": True, "compared": True, "list": "backup-list.txt"}
        for content, recorded in (("src/\ufffd.txt\n", "src/\ufffd.txt\n"), ("src/a.t", "src/a.txt\n")):
            put(listed, content)
            put(self.backup, json.dumps(dict(record, listSha256=sha(recorded))))
            self.step("put", code=2)
            self.assertEqual(self.files(), start)
        with open(self.backup, "wb") as handle:
            handle.write(b'{"version":1,"note":"\xf0\x9f"}')
        self.assertIn("UTF-8", self.step("put", code=2))
        put(listed, "src/a.txt\n")
        put(self.backup, json.dumps(dict(record, listSha256=sha("src/a.txt\n"))))
        self.step("put")

    def test_names_that_differ_only_in_the_selector_are_one_finding(self):
        self.before()
        put(f"{self.root}/{self.PLAIN}", "same\n")
        put(f"{self.hub}/{self.MARKED}", "same\n")
        output = self.judge("--hub-moved-ok", code=1)
        self.assertIn("DIFFER ONLY IN U+FE0F", output)
        self.assertIn("same content", output)
        self.assertNotIn("only here", output)
        self.assertNotIn("only on the hub", output)

    def test_stage_never_creates_or_deletes_beside_a_selector_twin(self):
        put(f"{self.stage}/stage.json", json.dumps({"bases": {self.MARKED: None}}))
        shutil.rmtree(f"{self.stage}/tree")
        put(f"{self.stage}/tree/{self.MARKED}", "new\n")
        put(f"{self.root}/{self.PLAIN}", "mine\n")
        start = self.files()
        self.assertIn("differs only in U+FE0F", self.before(code=2, hub=False))
        os.remove(f"{self.root}/{self.PLAIN}")
        self.before()
        self.step("put")
        os.rename(f"{self.root}/{self.MARKED}", f"{self.root}/{self.PLAIN}")
        renamed = self.files()
        self.assertIn("differs only in U+FE0F", self.step("back", code=2))
        self.assertEqual(self.files(), renamed)
        self.assertNotEqual(start, renamed)


class TwinsThatBothExist(Box):
    def test_a_stage_path_that_exists_is_used_although_a_twin_folder_lies_beside_it(self):
        put(f"{self.root}/t\u2699\ufe0f/a.txt", "a\n")
        put(f"{self.root}/t\u2699/b.txt", "b\n")
        put(f"{self.stage}/stage.json", json.dumps({"bases": {"t\u2699\ufe0f/a.txt": sha("a\n")}}))
        shutil.rmtree(f"{self.stage}/tree")
        put(f"{self.stage}/tree/t\u2699\ufe0f/a.txt", "new\n")
        start = self.files()
        self.before()
        self.step("put")
        self.step("back")
        self.assertEqual(self.files(), start)


class Backup(Box):
    def test_record_that_nothing_is_unsent(self):
        self.before()
        for change in ({"nothingUnsent": False}, {"nothingUnsent": "yes"}, {"nothingUnsent": True, "originId": "g1-m08"}):
            put(self.backup, json.dumps(dict({"version": 1, "originId": "g1-m07"}, **change)))
            self.assertIn("does not say", self.step("put", code=2), change)
        put(self.backup, json.dumps({"version": 1, "originId": "g1-m07", "nothingUnsent": True}))
        self.step("put")

    def test_put_needs_a_finished_compared_backup_of_this_machine(self):
        self.before()
        start = self.files()
        good = {"version": 1, "originId": "g1-m07", "complete": True, "compared": True}
        for change in ({"complete": False}, {"compared": False}, {"originId": "g1-m08"}, {"complete": "yes"}, {"version": 2}):
            put(self.backup, json.dumps(dict(good, **change)))
            self.assertIn("does not say", self.step("put", code=2), change)
        os.remove(self.backup)
        self.assertIn("does not say", self.step("put", code=2))
        self.assertIn("needs --backup", self.run_tool("put", "--root", self.root, "--state", self.state, code=2))
        self.assertEqual(self.files(), start)
        put(self.backup, json.dumps(good))
        self.step("put")
        self.assertEqual(json.loads(text(f"{self.state}/backup.json"))["sha256"], sha(json.dumps(good)))


class Refusals(Box):
    def unchanged(self, start):
        self.assertEqual(self.files(), start)

    def test_not_paused(self):
        for value in (None, '{"version":1,"enabled":true}', "broken", "[]"):
            if value is None:
                os.remove(f"{self.root}/.cache/f/sync.json")
            else:
                self.pause(value)
            start = self.files()
            self.assertIn("not paused", self.before(code=2, hub=False))
            self.unchanged(start)

    def test_put_back_compare_refuse_when_syncing_is_on_again(self):
        self.before()
        self.pause('{"version":1,"enabled":true}')
        start = self.files()
        for command, extra in (("put", ()), ("back", ()), ("wanted", ("--out", self.want)), ("compare", ("--hub", self.list))):
            self.assertIn("not paused", self.step(command, *extra, code=2))
        self.unchanged(start)

    def test_hub(self):
        for origin in ("g1-server", "g2-server"):
            self.machine(origin)
            self.assertIn("hub", self.before(code=2, hub=False))

    def test_no_machine_record(self):
        os.remove(f"{self.root}/.cache/f/machine.json")
        self.assertIn("not a fleet worktree", self.before(code=2, hub=False))

    def test_machine_is_not_at_the_stage_base(self):
        put(f"{self.root}/src/a.mjs", "someone's edit\n")
        self.assertIn("does not hold the text", self.before(code=2, hub=False))
        self.assertFalse(os.path.exists(f"{self.state}/manifest.json"))

    def test_second_before_never_overwrites(self):
        self.before()
        self.step("put")
        self.assertIn("never overwritten", self.before(code=2, hub=False))

    def test_stage_path_outside_or_not_shared(self):
        for path, expected in (("../escape", "unsafe"), ("/etc/hosts", "unsafe"), (".git/HEAD", "unsafe"), ("node_modules/y.js", "not shared"), (".cache/f/machine.json", "not shared")):
            put(f"{self.stage}/stage.json", json.dumps({"bases": {path: None}, "deletes": [path]}))
            shutil.rmtree(f"{self.stage}/tree", ignore_errors=True)
            self.assertIn(expected, self.before(code=2, hub=False), path)

    def test_stage_path_through_a_link(self):
        os.rename(f"{self.root}/src", f"{self.box}/elsewhere")
        os.symlink(f"{self.box}/elsewhere", f"{self.root}/src")
        self.assertIn("symbolic link", self.before(code=2, hub=False))

    def test_two_stages_with_one_path(self):
        self.assertIn("same path", self.step("before", "--stage", self.stage, "--stage", self.stage, code=2))

    def test_a_stage_built_on_an_earlier_one(self):
        second = os.path.join(self.box, "second")
        put(f"{second}/stage.json", json.dumps({"bases": {"src/a.mjs": sha("a new\n")}}))
        put(f"{second}/tree/src/a.mjs", "a newest\n")
        start = self.files()
        self.assertIn("same path", self.step("before", "--stage", second, "--stage", self.stage, code=2))
        self.step("before", "--stage", self.stage, "--stage", second)
        self.step("put")
        self.assertEqual(text(f"{self.root}/src/a.mjs"), "a newest\n")
        self.step("back")
        self.assertEqual(self.files(), start)

    def test_a_temporary_pause_is_lifted_by_the_healer_and_refused(self):
        self.pause('{"version":1,"enabled":false,"intent":"temporary"}')
        self.assertIn("temporary", self.before(code=2, hub=False))

    def test_state_inside_the_worktree(self):
        self.assertIn("outside the worktree", self.run_tool("before", "--root", self.root, "--state", f"{self.root}/s", "--stage", self.stage, code=2))

    def test_put_without_before(self):
        self.assertIn("run `before`", self.step("put", code=2))

    def test_receive_only_marker(self):
        self.before()
        self.step("put")
        put(f"{self.root}/.cache/f/boot/rebaseline.json", "{}")
        start = self.files()
        self.assertIn("marker", self.step("back", code=2))
        self.assertIn("marker", self.step("put", code=2))
        self.unchanged(start)

    def test_third_text_on_a_stage_path_stops_back_before_it_writes(self):
        self.before()
        self.step("put")
        put(f"{self.root}/src/new/b.mjs", "a person's version\n")
        start = self.files()
        self.assertIn("nothing written", self.step("back", code=2))
        self.unchanged(start)

    def test_damaged_saved_copy(self):
        self.before()
        self.step("put")
        put(f"{self.state}/saved/0", "rot\n")
        self.assertIn("damaged", self.step("back", code=2))

    def test_cut_off_stage_answer(self):
        self.before()
        os.remove(f"{self.state}/manifest.json")
        with open(self.first, "r+", encoding="utf-8") as handle:
            handle.truncate(len(handle.read().encode()) // 2)
        self.assertIn("not whole", self.step("before", "--stage", self.stage, "--hub", self.first, code=2))


class Crashes(Box):
    def crash(self, command, after):
        done = subprocess.run([sys.executable, "-I", "-B", "-c", CRASH, SCRIPT, str(after), command, "--root", self.root, "--state", self.state, "--backup", self.backup], capture_output=True, text=True, timeout=60, env=dict(os.environ, PAUSE_SLACK=str(SLACK)))
        self.assertEqual(done.returncode, 70, done.stderr)

    def test_crash_in_put_then_either_way(self):
        start = self.files()
        self.before()
        self.crash("put", 1)
        self.assertEqual(text(f"{self.root}/src/a.mjs"), "a new\n")
        self.assertFalse(os.path.exists(f"{self.root}/src/new/b.mjs"))
        self.step("back")
        self.assertEqual(self.files(), start)
        self.crash("put", 1)
        self.step("put")
        self.assertEqual(text(f"{self.root}/src/new/b.mjs"), "b new\n")

    def test_crash_in_back(self):
        start = self.files()
        self.before()
        for after in (0, 1):
            self.step("put")
            self.crash("back", after)
            self.step("back")
            self.assertEqual(self.files(), start)


class SharedRule(unittest.TestCase):
    """The same vectors the TypeScript, Rust and Python twins of the replica read."""

    @classmethod
    def setUpClass(cls):
        with open(FIXTURE, encoding="utf-8") as handle:
            cls.fixture = json.load(handle)

    def test_ignore(self):
        for row in self.fixture["ignore"]:
            lines = text(os.path.join(REPOSITORY, ".gitignore")) if row.get("source") == "repository" else "\n".join(row["lines"])
            rules = tool.Ignore(lines)
            for case in row["cases"]:
                self.assertEqual(rules.ignores(case["path"], case["directory"]), case["ignored"], (row["name"], case))

    def test_names_links_git_local_litter(self):
        for case in self.fixture["paths"]:
            path = case["path"] * case.get("times", 1) + case.get("suffix", "")
            self.assertEqual(tool.refused_name(path), case["refusal"], case)
        for case in self.fixture["links"]:
            self.assertEqual(tool.unsafe_link(case["path"], case["target"]), case["refusal"] is not None, case)
        for case in self.fixture["git"]:
            self.assertEqual(tool.git_shared(case["path"]), case["shared"], case)
        for case in self.fixture["localOnly"]:
            if not case["path"].startswith(".cache"):
                self.assertEqual(tool.local_only(case["path"]), case["localOnly"], case)
        for case in self.fixture["litter"]:
            self.assertEqual(tool.litter(case["path"]), case["litter"], case)


if __name__ == "__main__":
    unittest.main()
