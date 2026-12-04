"""🧪 Verify canonical CAD smoke requires the bilingual surface witness roster."""

import sys
import importlib.util
import io
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

TICKET = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("cad_smoke", TICKET / "smoke-canonical-cad.py")
SMOKE = importlib.util.module_from_spec(SPEC)
sys.dont_write_bytecode = True
SPEC.loader.exec_module(SMOKE)

STEPS = json.loads((TICKET / "canonical-cad-surface-checks.json").read_text())


class CanonicalCadSurfaceLaw(unittest.TestCase):
    def verdict(self, rows):
        with tempfile.TemporaryDirectory(dir=SMOKE.GENERATED) as temporary:
            output = Path(temporary)

            def run_browser(*_args, **kwargs):
                Path(kwargs["env"]["SEMIO_CAD_JOURNEY_STARTED"]).write_text("17")
                (output / "cad-journey.json").write_text(json.dumps(rows))
                return SimpleNamespace(wait=lambda **_: 0)

            with patch.object(SMOKE.subprocess, "Popen", side_effect=run_browser), patch.object(SMOKE, "stop"):
                return SMOKE.verify_browser("http://127.0.0.1:6020/", {}, {}, io.StringIO(), output)

    def test_browser_wait_starts_the_execution_budget_only_after_admission(self):
        with tempfile.TemporaryDirectory(dir=SMOKE.GENERATED) as temporary:
            marker = Path(temporary) / "cad-journey.started"
            waits = []

            def wait(timeout):
                waits.append(timeout)
                if len(waits) == 1:
                    marker.write_text("17")
                    raise SMOKE.subprocess.TimeoutExpired("browser", timeout)
                return 0

            log = io.StringIO()
            self.assertEqual(SMOKE.wait_browser(SimpleNamespace(wait=wait), marker, log), 0)
            self.assertEqual(waits, [1, SMOKE.BROWSER_RUNTIME_SECONDS])
            self.assertIn("started after admission", log.getvalue())

    def test_browser_admission_and_execution_timeouts_identify_the_phase(self):
        with tempfile.TemporaryDirectory(dir=SMOKE.GENERATED) as temporary:
            marker = Path(temporary) / "cad-journey.started"
            log = io.StringIO()
            with patch.object(SMOKE.time, "monotonic", side_effect=[0, SMOKE.BROWSER_ADMISSION_SECONDS + 1]):
                self.assertEqual(SMOKE.wait_browser(SimpleNamespace(), marker, log), 124)
            self.assertIn("admission did not finish", log.getvalue())
            marker.write_text("17")
            def wait(**_):
                raise SMOKE.subprocess.TimeoutExpired("browser", 17)

            with patch.object(SMOKE, "BROWSER_RUNTIME_SECONDS", 17):
                self.assertEqual(SMOKE.wait_browser(SimpleNamespace(wait=wait), marker, log), 124)
            self.assertIn("17 execution seconds", log.getvalue())

    def test_a_zero_status_before_browser_start_is_not_a_verdict(self):
        cases = json.loads((TICKET / "cad-browser-start-vectors.json").read_text(encoding="utf-8"))
        with tempfile.TemporaryDirectory(dir=SMOKE.GENERATED) as temporary:
            marker = Path(temporary) / "cad-journey.started"
            for case in cases:
                with self.subTest(case=case):
                    marker.unlink(missing_ok=True)
                    if case["admitted"]:
                        marker.write_text("17")
                    browser = SimpleNamespace(wait=lambda **_: case["childExit"])
                    self.assertEqual(SMOKE.wait_browser(browser, marker, io.StringIO()), case["expectedExit"])

    def test_exact_bilingual_surface_roster_passes(self):
        self.assertEqual(self.verdict([{"step": step, "pass": True} for step in STEPS]), 0)

    def test_duplicate_and_wrong_language_cannot_complete_a_surface_run(self):
        for replacement in (STEPS[0], STEPS[-1].replace("de:", "fr:", 1)):
            with self.subTest(replacement=replacement):
                rows = [{"step": step, "pass": True} for step in [*STEPS[:-1], replacement]]
                self.assertEqual(self.verdict(rows), 2)

    def test_both_obj_round_trips_are_required(self):
        for language in ("en", "de"):
            missing = f"{language}: export OBJ and import it into a fresh document"
            self.assertIn(missing, STEPS)
            with self.subTest(language=language):
                rows = [{"step": step, "pass": True} for step in STEPS if step != missing]
                self.assertEqual(self.verdict(rows), 2)

    def test_child_history_witness_is_required_in_both_languages(self):
        journey = (TICKET / "cad-journey.ts").read_text()
        probe = (TICKET / "cad-child-history-probe.ts").read_text()
        self.assertIn('await runChildHistory(browser, language)', journey)
        self.assertIn('if (import.meta.main)', probe)
        self.assertNotIn('InteractionCommands', probe)
        self.assertNotIn('__childHistoryTrace', probe)
        self.assertNotIn("observeArchiveLoads", probe)
        self.assertNotIn("readArchiveLoads", probe)
        public = probe.index('getByText(importNotice, { exact: true })')
        selected = probe.index('await (await chooser).setFiles(archive)', public)
        opened = probe.index('await opened;', selected)
        self.assertGreater(probe.index('await switchChildBranch(freshPage', opened), opened)
        for language in ("en", "de"):
            for name in ("discover child history editor", "open the moved child mutation", "edit and review the moved child", "create and switch the child history alternative", "export and reopen the overwritten child archive"):
                missing = f"{language}: {name}"
                self.assertIn(missing, STEPS)
                with self.subTest(step=missing):
                    rows = [{"step": step, "pass": True} for step in STEPS if step != missing]
                    self.assertEqual(self.verdict(rows), 2)

    def test_managed_example_replacement_is_required_in_both_languages(self):
        source = (TICKET / "cad-journey-io.ts").read_text()
        self.assertIn("assertExampleReplacement(", source)
        for language in ("en", "de"):
            missing = f"{language}: open example replaces the current objects"
            self.assertIn(missing, STEPS)
            self.assertEqual(self.verdict([{"step": step, "pass": True} for step in STEPS if step != missing]), 2)

    def test_managed_exports_are_required_in_both_languages(self):
        source = (TICKET / "cad-journey-io.ts").read_text()
        self.assertIn("if (cadExportScenarioIncludes(scenario))", source)
        self.assertIn("compareCadMeshes(objWitness, geometry)", source)
        for language, label in (("en", "Save Current"), ("de", "Aktuelles speichern")):
            for format in ("STEP", "OBJ", "STL"):
                missing = f"{language}: {label} as {format} downloads a {format} file"
                self.assertIn(missing, STEPS)
                with self.subTest(step=missing):
                    self.assertEqual(self.verdict([{"step": step, "pass": True} for step in STEPS if step != missing]), 2)

    def test_managed_import_checks_are_required_in_both_languages(self):
        journey = (TICKET / "cad-journey.ts").read_text()
        io_journey = (TICKET / "cad-journey-io.ts").read_text()
        self.assertIn('await runCadIo(browser, language, "managed")', journey)
        self.assertIn('if (import.meta.main)', io_journey)
        for language, label in (("en", "Import CAD File"), ("de", "CAD-Datei importieren")):
            for name in ("with a valid STEP adds an undoable object", "with a valid STL adds an undoable object", "with a malformed DWG shows a refusal notice", "with an unknown format shows a refusal notice", "with an oversize file is refused or cancelled and changes nothing", "cancelled changes nothing"):
                missing = f"{language}: {label} {name}"
                self.assertIn(missing, STEPS)
                with self.subTest(step=missing):
                    rows = [{"step": step, "pass": True} for step in STEPS if step != missing]
                    self.assertEqual(self.verdict(rows), 2)

    def test_managed_editing_witness_is_required_in_both_languages(self):
        journey = (TICKET / "cad-journey.ts").read_text()
        editing = (TICKET / "cad-journey-editing.ts").read_text()
        self.assertIn('await runCadEditing(browser, language)', journey)
        self.assertIn('if (import.meta.main)', editing)
        for language in ("en", "de"):
            for name in ("addObject adds a tree item", "gumball: Dislocate utility shows a handle, an axis drag moves the selection and the position persists", "duplicate adds a copy", "delete removes the selected object", "Building Search starts and commits Place Wall", "Catalogue Wall adds an object"):
                missing = f"{language}: {name}"
                self.assertIn(missing, STEPS)
                with self.subTest(step=missing):
                    rows = [{"step": step, "pass": True} for step in STEPS if step != missing]
                    self.assertEqual(self.verdict(rows), 2)

    def test_managed_add_history_is_required_in_both_languages(self):
        editing = (TICKET / "cad-journey-editing.ts").read_text()
        history = (TICKET / "cad-journey-history.ts").read_text()
        self.assertIn("await runAddHistory(s, c, base, language)", editing)
        self.assertIn("await assertMoveHistory(", editing)
        self.assertIn("if (import.meta.main)", history)
        self.assertIn("document.elementFromPoint(1300, 300)", history)
        self.assertIn("element.contains(target)", history)
        self.assertIn("a text input must not consume the undo shortcut", history)
        for language in ("en", "de"):
            for name in json.loads((TICKET / "canonical-history-steps.json").read_text()):
                missing = f"{language}: {name}"
                self.assertIn(missing, STEPS)
                with self.subTest(step=missing):
                    rows = [{"step": step, "pass": True} for step in STEPS if step != missing]
                    self.assertEqual(self.verdict(rows), 2)

    def test_managed_context_pointer_witness_is_required_in_both_languages(self):
        journey = (TICKET / "cad-journey.ts").read_text()
        context = (TICKET / "cad-journey-context.ts").read_text()
        self.assertIn("await runCadContext(browser, language, false)", journey)
        self.assertIn("if (import.meta.main)", context)
        self.assertIn("if (diagnostics) {", context)
        diagnostic_routes = context.split("if (diagnostics) {", 1)[1].split("    await boot(s);", 1)[0]
        self.assertEqual(diagnostic_routes.count("await page.route("), 3)
        self.assertEqual(context.count("await page.route("), 3)
        self.assertIn("button: \"right\"", context)
        self.assertIn("assert.deepEqual(after, before.filter(id => id !== target)", context)
        for language in ("en", "de"):
            for name in ("right-click Building pane and duplicate", "right-click Building pane and delete"):
                missing = f"{language}: {name}"
                self.assertIn(missing, STEPS)
                with self.subTest(step=missing):
                    rows = [{"step": step, "pass": True} for step in STEPS if step != missing]
                    self.assertEqual(self.verdict(rows), 2)

    def test_managed_viewer_role_witness_is_required_in_both_languages(self):
        journey = (TICKET / "cad-journey.ts").read_text()
        viewer = (TICKET / "cad-journey-viewer.ts").read_text()
        self.assertIn("await runCadViewer(browser, language)", journey)
        self.assertIn("diagnostics = false", viewer)
        self.assertIn("if (diagnostics) await observeRolePreparation(", viewer)
        self.assertIn("if (import.meta.main)", viewer)
        for language in ("en", "de"):
            missing = f"{language}: viewer displays the edited document with a read-only Shape pane"
            self.assertIn(missing, STEPS)
            with self.subTest(step=missing):
                rows = [{"step": step, "pass": True} for step in STEPS if step != missing]
                self.assertEqual(self.verdict(rows), 2)

    def test_a_failed_named_surface_is_rejected(self):
        rows = [{"step": step, "pass": step != STEPS[0]} for step in STEPS]
        self.assertEqual(self.verdict(rows), 2)


if __name__ == "__main__":
    unittest.main()
