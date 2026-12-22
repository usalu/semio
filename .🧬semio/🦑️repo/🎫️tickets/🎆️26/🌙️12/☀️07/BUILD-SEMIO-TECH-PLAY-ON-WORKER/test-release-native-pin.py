"""🧪️ Verify release frontend selection without launchd or real builds."""
import hashlib
import importlib.util
import json
import os
import plistlib
import subprocess
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
GENERATED.mkdir(exist_ok=True)
spec = importlib.util.spec_from_file_location("release_agent", TICKET / "install-release-agent.py")
agent = importlib.util.module_from_spec(spec)
spec.loader.exec_module(agent)


class FrontendPinTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(dir=GENERATED)
        self.addCleanup(self.temp.cleanup)
        self.home = Path(self.temp.name)
        self.identity = "a" * 64
        self.directory = self.home / ".local/share/semio/repo/g" / self.identity
        self.directory.mkdir(parents=True)
        self.frontend = self.directory / "repo"
        self.frontend.write_bytes(b"fixture frontend")
        self.frontend.chmod(0o700)
        self.release = self.directory / "release-source.json"
        self.release.write_bytes(b"fixture release")
        self.pair = {"version": 1, "platform": "darwin",
                     "frontend": hashlib.sha256(self.frontend.read_bytes()).hexdigest(),
                     "release": hashlib.sha256(self.release.read_bytes()).hexdigest()}
        (self.directory / "pair.json").write_text(json.dumps(self.pair))

    def test_only_exact_verified_pair_is_admitted(self):
        self.assertEqual(agent.validated_native_frontend(self.home, self.identity),
                         (self.frontend, self.pair["frontend"], self.pair["release"]))
        self.frontend.write_bytes(b"changed")
        with self.assertRaises(ValueError):
            agent.validated_native_frontend(self.home, self.identity)

    def test_rejects_bad_identity_release_and_symlink(self):
        with self.assertRaises(ValueError):
            agent.validated_native_frontend(self.home, "../outside")
        self.release.write_bytes(b"changed")
        with self.assertRaises(ValueError):
            agent.validated_native_frontend(self.home, self.identity)
        self.release.write_bytes(b"fixture release")
        self.frontend.unlink()
        self.frontend.symlink_to(self.release)
        with self.assertRaises(ValueError):
            agent.validated_native_frontend(self.home, self.identity)

    def test_command_only_pin_keeps_logical_argv_and_existing_variants(self):
        root = Path.cwd().resolve()
        launcher = self.home / ".local/share/semio/launcher/bin/repo"
        launcher.parent.mkdir(parents=True)
        launcher.write_bytes(b"launcher")
        tag = hashlib.sha256(os.fsencode(root)).hexdigest()[:12]
        consent = self.home / "Library/Application Support/semio/access" / tag / "launcher.json"
        consent.parent.mkdir(parents=True)
        consent.write_text(json.dumps({"sha256": hashlib.sha256(b"launcher").hexdigest()}))
        with patch.object(agent, "install_job", return_value="fixture") as install:
            agent.register(root, TICKET, self.home, True, True, self.identity)
        command, supervisor = install.call_args_list[0].args[1], install.call_args_list[1].args[1]
        previous = install.call_args_list[0].args[2]
        self.assertEqual(command["EnvironmentVariables"]["SEMIO_RELEASE_FRONTEND_ID"], self.identity)
        self.assertNotIn("SEMIO_RELEASE_FRONTEND_ID", supervisor["EnvironmentVariables"])
        self.assertEqual(command["ProgramArguments"][2], str(self.home / ".local/bin/repo"))
        self.assertTrue(any("SEMIO_RELEASE_FRONTEND_ID" not in row["EnvironmentVariables"] for row in previous))
        self.assertEqual(command["EnvironmentVariables"]["SEMIO_FLEET_FETCH"], "off")
        self.assertEqual(command["EnvironmentVariables"]["SEMIO_SOURCE_SNAPSHOT_REUSE"], "last")

    def test_unrelated_or_active_service_is_never_replaced(self):
        path = self.home / "Library/LaunchAgents" / (agent.COMMAND_LABEL + ".plist")
        path.parent.mkdir(parents=True)
        desired = {"Label": agent.COMMAND_LABEL, "ProgramArguments": ["wanted"]}
        previous = {"Label": agent.COMMAND_LABEL, "ProgramArguments": ["previous"]}
        unrelated = {"Label": agent.COMMAND_LABEL, "ProgramArguments": ["unrelated"]}
        running = subprocess.CompletedProcess([], 0, stdout="\tstate = running\n", stderr="")
        with patch.object(agent.subprocess, "run", return_value=running) as run:
            for installed, allowed in ((unrelated, (previous,)), (previous, (previous,))):
                path.write_bytes(plistlib.dumps(installed))
                with self.assertRaises(ValueError):
                    agent.install_job(self.home, desired, allowed)
                self.assertEqual(plistlib.loads(path.read_bytes()), installed)
            self.assertTrue(all(call.args[0][1] == "print" for call in run.call_args_list))

    def test_real_installed_pair_is_verified_without_mutation(self):
        identity = "f367b29d342feb4d565f3855c61ea664d539d2525fa0bf3cbd57bf859e48d8d2"
        directory = Path.home() / ".local/share/semio/repo/g" / identity
        if not directory.exists():
            self.skipTest("installed pair absent on this host")
        path, digest, release = agent.validated_native_frontend(Path.home(), identity)
        self.assertEqual(path, directory / "repo")
        self.assertEqual(digest, "c4892cd63ae91d52d20e65a0f3c395cf65b42b242e40ec3087c82cd1ba4149ce")
        self.assertEqual(release, "f044ddb6026c2ab488e7e6cb5c235987320fc10eb29f338347a31b9c14c0a92d")


if __name__ == "__main__":
    unittest.main()
