import runpy
import unittest
from pathlib import Path
from unittest.mock import MagicMock, patch

source = Path(__file__).with_name("verify-pages.py")
module = runpy.run_path(str(source))
verify = module["verify"]

class RoutingTest(unittest.TestCase):
    def run_suites(self, suites):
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
            events.append(Path(args[6]).name)
            return MagicMock(returncode=0)
        thread = MagicMock()
        with patch.dict(verify.__globals__, {"runpy": MagicMock(run_path=load), "subprocess": MagicMock(run=run), "Thread": MagicMock(return_value=thread)}), patch.object(Path, "mkdir"):
            verify(Path("/candidate"), output, 29, 7482, suites)
        return events

    def test_default_and_selected_suites(self):
        self.assertEqual(self.run_suites(None), ["smoke", "acceptance.mjs", "shell.mjs", "touch.mjs", "stdio-activation.mjs", "offline.mjs"])
        self.assertEqual(self.run_suites(["touch", "offline"]), ["smoke", "touch.mjs", "offline.mjs"])
        self.assertEqual(self.run_suites(["offline"]), ["smoke", "offline.mjs"])

if __name__ == "__main__":
    unittest.main()
