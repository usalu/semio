"""🧪 Exercise the current release preflight against exact source mutations."""

from hashlib import sha256
import json
from pathlib import Path
import runpy
import sys
import unittest
from unittest.mock import patch


gate = runpy.run_path(str(Path(__file__).with_name("🐍️verify-next-block-release.py")))


class SignedProtocolTest(unittest.TestCase):
    def setUp(self):
        self.sources = gate["signed_protocol_sources"](Path.cwd())
        self.check = gate["check_signed_protocol"]
        self.witness = self.check(self.sources)

    def test_workspace_sources_share_the_pin(self):
        self.assertEqual(self.witness, gate["verify_signed_protocol"](Path.cwd()))

    def test_foreign_schema_version_is_rejected(self):
        schema = json.loads(self.sources["schema"])
        owner = schema["properties"]["owner"]["properties"]["appChannelVersion"]
        owner["const"] += 1
        with self.assertRaisesRegex(ValueError, "schema"):
            self.check({**self.sources, "schema": json.dumps(schema).encode()})

    def test_last_fixture_must_share_the_pin(self):
        vectors = json.loads(self.sources["vectors"])
        vectors[-1]["owner"]["appChannelVersion"] += 1
        with self.assertRaisesRegex(ValueError, "vectors"):
            self.check({**self.sources, "vectors": json.dumps(vectors).encode()})

    def test_nested_action_schema_must_share_the_pin(self):
        schema = json.loads(self.sources["action schema"])
        version = schema["definitions"]["owner"]["properties"]["appChannelVersion"]["const"]
        schema["definitions"]["extra"] = {"properties": {"appChannelVersion": {"const": version + 1}}}
        with self.assertRaisesRegex(ValueError, "action schema"):
            self.check({**self.sources, "action schema": json.dumps(schema).encode()})

    def test_nested_action_vector_must_share_the_pin(self):
        vectors = json.loads(self.sources["action vectors"])
        vectors["request"]["appChannelVersion"] += 1
        with self.assertRaisesRegex(ValueError, "action vectors"):
            self.check({**self.sources, "action vectors": json.dumps(vectors).encode()})

    def test_host_declarations_must_be_unique(self):
        for host in ("TypeScript", "Rust"):
            with self.subTest(host=host), self.assertRaisesRegex(ValueError, host):
                self.check({**self.sources, host: self.sources[host] * 2})

    def test_same_version_different_source_is_rejected_by_a_pinned_witness(self):
        with self.assertRaisesRegex(ValueError, "changed"):
            self.check({**self.sources, "schema": self.sources["schema"] + b" "}, self.witness)


class StagedReleaseArgumentsTest(unittest.TestCase):
    def test_strict_release_receives_all_consumers_and_carriers(self):
        ticket = Path(__file__).resolve().parent
        wrapper = ticket / "🐍️verify-staged-block-for-pages.py"
        main = runpy.run_path(str(wrapper))["main"]
        calls = []
        verified = []
        root = ticket / "🗑️generated"
        stage = root / "example-stage"
        destination = root / "example-destination"
        module = gate["BLOCK_MODULE"]
        receipt = b"installed receipt"
        open_face = b"independently pinned open face"
        consumer = lambda variant, *args, **kwargs: root / variant
        releases = {
            "verify_signed_protocol": lambda workspace, expected=None: verified.append(expected) or {"schema": "witness"},
            "wait_for_builds": lambda *args: None,
            "PUZZLE_RELEASE_RECEIPT": root / "puzzle-receipt.json",
            "BLOCK_MODULE": module,
        }
        handoff = {
            "run_receipt": lambda identifier: root / identifier / "run.json",
            "consumer": consumer,
            "CARRIERS": (("--brep-open-face-carrier", "pinned-open-face", sha256(open_face).hexdigest()),),
        }
        inputs = {
            destination / ".semio-site.json": receipt,
            stage / ".semio-site.json": b"staged receipt",
            releases["PUZZLE_RELEASE_RECEIPT"]: b"puzzle guest",
            root / "pinned-open-face.sbrep": open_face,
        }
        carriers = [root / f"{name}-{'0' * 32}.sbrep" for name in ("Window", "Cylinder", "Sphere")]
        arguments = [
            str(wrapper), "--block-run", "block", "--puzzle-run", "puzzle", "--carrier-run", "carriers",
            "--staged", str(stage), "--destination", str(destination), "--previous-guest-sha", "previous",
        ]
        with (
            patch.object(sys, "argv", arguments),
            patch.object(runpy, "run_path", side_effect=[releases, handoff]),
            patch.object(Path, "is_file", return_value=True),
            patch.object(Path, "read_bytes", lambda path: inputs[path]),
            patch.object(Path, "read_text", return_value="\n".join(map(str, carriers))),
            patch.object(Path, "resolve", lambda path, **kwargs: path.absolute()),
            patch("subprocess.run", side_effect=lambda command, **kwargs: calls.append(command)),
        ):
            main()
        self.assertEqual(verified, [None, {"schema": "witness"}])
        self.assertEqual(len(calls), 1)
        options = dict(zip(calls[0][3::2], calls[0][4::2], strict=True))
        self.assertEqual(options["--component-receipt"], str(stage / module / "🧾️receipt.json"))
        self.assertEqual(options["--expected-destination-receipt"], sha256(receipt).hexdigest())
        self.assertEqual(options["--puzzle2d-candidate"], str(consumer("puzzle2d")))
        self.assertEqual(options["--puzzle3d-candidate"], str(consumer("puzzle3d")))
        self.assertEqual(options["--puzzle-candidate"], str(consumer("puzzle5d")))
        self.assertEqual(options["--brep-open-face-carrier"], str(root / "pinned-open-face.sbrep"))
        for option, path in zip(("--brep-through-hole-carrier", "--brep-periodic-carrier", "--brep-sphere-carrier"), carriers, strict=True):
            self.assertEqual(options[option], str(path))


class PromotionWitnessTest(unittest.TestCase):
    def test_promotion_watch_rejects_protocol_changes_before_opening_candidate(self):
        ticket = Path(__file__).resolve().parent
        promote = runpy.run_path(str(ticket / "🐍️verify-release-puzzle-handoffs.py"))["promote_after_handoff"]
        calls = []

        def verify(workspace, expected=None):
            calls.append(expected)
            if expected is not None:
                raise ValueError("Signed protocol sources changed during release verification")
            return {"schema": "initial"}

        with (
            patch.dict(promote.__globals__, {
                "run_receipt": lambda identifier: Path(identifier),
                "release_verifier": {
                    "verify_signed_protocol": verify,
                    "wait_for_builds": lambda *args: calls.append("waited"),
                },
            }),
            patch.object(Path, "read_bytes", return_value=b"installed receipt"),
            patch("subprocess.run") as launch,
        ):
            with self.assertRaisesRegex(ValueError, "sources changed"):
                promote("block", "handoff", ticket / "🗑️generated/site", {})
        self.assertEqual(calls, [None, "waited", {"schema": "initial"}])
        launch.assert_not_called()


if __name__ == "__main__":
    unittest.main()
