"""🧪 Exercise guarded handoff receipt and custody refusal without starting processes."""
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

HERE = Path(__file__).parent
spec = importlib.util.spec_from_file_location("watch", HERE / "handoff-acceptance-watch.py")
watch = importlib.util.module_from_spec(spec)
spec.loader.exec_module(watch)

class Tests(unittest.TestCase):
    def test_wait_is_bounded_and_refuses_disappearance(self):
        clock = [0]
        def wait(): clock[0] += 1
        with self.assertRaisesRegex(ValueError, "timed out"):
            watch.wait_for_launch(lambda: "Handoff waiting\n", lambda: True, lambda: clock[0], wait, 2)
        with self.assertRaisesRegex(ValueError, "exited"):
            watch.wait_for_launch(lambda: "", lambda: False, lambda: 0, wait, 2)
        row = {"a": 1}
        self.assertEqual(watch.wait_for_launch(lambda: json.dumps(row) + "\nlaunched\n", lambda: False, lambda: 0, wait, 2), json.dumps(row) + "\nlaunched\n")

    def test_receipt_and_custody(self):
        with tempfile.TemporaryDirectory(dir=HERE / "🗑️generated") as d:
            generated = Path(d)
            prefix = generated / "h-0123456789abcdef"
            row = {"prefix":str(prefix),"supervisor":123,"root":124,"exit":str(prefix.with_suffix(".exit")),"wrapper":122}
            log = json.dumps(row) + "\nlaunched\n"
            prefix.with_suffix(".launch.json").write_text(json.dumps({"supervisor":123,"root":124}))
            prefix.with_suffix(".pid").write_text("123\n")
            prefix.with_suffix(".root.pid").write_text("124\n")
            result = watch.validate(log, generated, lambda root: [(124, "r"), (123, "s"), (122, "w")])
            self.assertEqual(result, row)
            for invalid in ["", json.dumps(row), log + log, json.dumps(dict(row, exit="/tmp/wrong"))+"\nlaunched\n"]:
                with self.assertRaises(ValueError): watch.validate(invalid,generated,lambda root: [(124,"r"),(123,"s"),(122,"w")])
            with self.assertRaises(ValueError): watch.validate(log,generated,lambda root: [(124,"r")])
            with self.assertRaises(ValueError): watch.validate(log,generated,lambda root: [(124,"r"),(123,"s")])
            extra = generated / "h-fedcba9876543210.launch.json"
            extra.write_text("{}")
            with self.assertRaises(ValueError): watch.validate(log,generated,lambda root: [(124,"r"),(123,"s"),(122,"w")])
            extra.unlink()
            prefix.with_suffix(".pid").write_text("125\n")
            with self.assertRaises(ValueError): watch.validate(log,generated,lambda root: [(124,"r"),(123,"s"),(122,"w")])
            prefix.with_suffix(".pid").write_text("123\n")
            prefix.with_suffix(".exit").write_text("0\n")
            with self.assertRaises(ValueError): watch.validate(log,generated,lambda root: [(124,"r"),(123,"s"),(122,"w")])

if __name__ == "__main__": unittest.main()
