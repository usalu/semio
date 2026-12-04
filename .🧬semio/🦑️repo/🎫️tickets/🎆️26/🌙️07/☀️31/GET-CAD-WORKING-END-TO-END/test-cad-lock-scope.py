"""🎯️ Check scoped locked-metadata watcher selection without launching owners."""
import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location("cad_lock_proof", Path(__file__).with_name("watch-cad-cargo-lock-proof.py"))
watch = importlib.util.module_from_spec(spec)
spec.loader.exec_module(watch)

class Selection(unittest.TestCase):
    def test_scopes_and_existing_default(self):
        base = ["--label", "fixture", "--wait-pid", "123"]
        for extra, expected in [([], ["hub", "stdio"]), (["--scope", "hub"], ["hub"]), (["--scope", "stdio"], ["stdio"])]:
            args = watch.parse_args(base + extra)
            self.assertEqual([row[0] for row in watch.selected_jobs(args.scope)], expected)
            self.assertEqual(args.wait_pid, [123])
            self.assertEqual(args.label, "fixture")
    def test_unknown_scope_and_existing_invalid_arguments_refused(self):
        for argv in (["--label", "fixture", "--wait-pid", "123", "--scope", "other"], ["--label", "fixture", "--wait-pid", "123", "--wait-pid", "123"], ["--label", "invalid_label", "--wait-pid", "123"]):
            with self.assertRaises(SystemExit):
                watch.parse_args(argv)

if __name__ == "__main__": unittest.main()
