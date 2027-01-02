import runpy
import unittest
from pathlib import Path
from unittest.mock import MagicMock, patch

source = Path(__file__).with_name("verify-pages.py")
module = runpy.run_path(str(source))
verify = module["verify"]

class RoutingTest(unittest.TestCase):
    def run_suites(self, suites, fail=None):
        events = []
        server = MagicMock()
        server.server_port = 1234
        server.__enter__.return_value = server
        output = MagicMock()
        output.__truediv__.side_effect = lambda name: Path("/output") / name
        def load(path):
            if path.endswith("release-smoke.py"):
                return {"check_site": lambda *args, **kwargs: events.append("smoke")}
            return {"create_server": lambda *args: server}
        def run(args, **kwargs):
            events.append((Path(args[6]).name, args[7:]))
            return MagicMock(returncode=7 if Path(args[6]).name == fail else 0)
        thread = MagicMock()
        with patch.dict(verify.__globals__, {"runpy": MagicMock(run_path=load), "subprocess": MagicMock(run=run), "Thread": MagicMock(return_value=thread)}), patch.object(Path, "mkdir"):
            if fail:
                with self.assertRaisesRegex(SystemExit, r"gpx \(7\)"):
                    verify(Path("/candidate"), output, 29, 7482, suites)
            else:
                verify(Path("/candidate"), output, 29, 7482, suites)
        return events

    def test_default_and_selected_suites(self):
        default = self.run_suites(None)
        self.assertEqual([event if isinstance(event, str) else event[0] for event in default], ["smoke", "acceptance.mjs", "shell.mjs", "touch.mjs", "stdio-activation.mjs", "dxf-map.mjs", "offline.mjs"])
        self.assertEqual(default[-2], ("dxf-map.mjs", ["http://localhost:1234", "gpx"]))
        self.assertEqual([event[0] for event in self.run_suites(["touch", "offline"])[1:]], ["touch.mjs", "offline.mjs"])
        self.assertEqual([event[0] for event in self.run_suites(["offline"])[1:]], ["offline.mjs"])
        self.assertEqual(self.run_suites(["gpx"])[1:], [("dxf-map.mjs", ["http://localhost:1234", "gpx"])])

    def test_gpx_failure_propagates(self):
        self.run_suites(["gpx"], fail="dxf-map.mjs")

if __name__ == "__main__":
    unittest.main()
