import subprocess
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent


class JourneyScopeTest(unittest.TestCase):
    def test_portable_suite_scope(self):
        subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "test", str(HERE / "journey-portable.test.ts")], check=True)


if __name__ == "__main__":
    unittest.main()
