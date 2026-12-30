"""🧪 Check managed release admission errors without starting compilers."""
from contextlib import redirect_stdout
from io import StringIO
import json
from pathlib import Path
import runpy
import subprocess
import sys
import unittest
from unittest.mock import patch

verify = runpy.run_path(str(Path(__file__).with_name("🐍️retry-after-compiler-replacement.py")))
measure = verify["compiler_geometry"]


class GeometryObservation(unittest.TestCase):
    def test_preserves_current_repo_import_failure(self):
        failure = subprocess.CompletedProcess([], 1, "Run quote: activity\n", "SyntaxError: Export named 'foldEventCountsV1' not found")
        with patch.object(subprocess, "run", return_value=failure):
            with self.assertRaisesRegex(RuntimeError, r"status 1.*foldEventCountsV1"):
                measure()

    def test_selects_exact_authority_record_after_progress(self):
        success = subprocess.CompletedProcess([], 0, 'Run quote: activity\n{"actual":100,"quote":{"filesystemBytes":110}}\n', "")
        with patch.object(subprocess, "run", return_value=success):
            self.assertEqual(measure(), {"actual": 100, "quote": {"filesystemBytes": 110}})


    def test_storage_admission_has_its_own_top_level_result(self):
        main = verify["main"]
        geometry = {"actual": 100, "quote": {"filesystemBytes": 100}}
        output = StringIO()
        with patch.object(sys, "argv", ["compiler-admission", "--retry-storage"]), patch.dict(main.__globals__, {"await_compiler": lambda _deadline: geometry}), redirect_stdout(output):
            main()
        self.assertEqual(json.loads(output.getvalue()), {"compilerStorage": geometry})


if __name__ == "__main__":
    unittest.main()
