"""🧪 Test the local Process terminal evidence against the neutral contract fixture."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest

HERE = Path(__file__).parent
spec = importlib.util.spec_from_file_location("process_conformance", HERE / "conformance.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
fixture = json.loads((HERE / "conformance.fixture.json").read_text())

class EvidenceTest(unittest.TestCase):
    def test_exact_matrix_and_bindings(self):
        expected = {key: fixture[key] for key in ("nonce", "worker", "sourceDigest")}
        self.assertTrue(module.verify_process_conformance(fixture, expected))
        for mutate in (lambda x: x["cases"].pop(), lambda x: x["cases"].__setitem__(7, x["cases"][0]), lambda x: x.update(sourceDigest="0" * 64), lambda x: x.update(componentSha256="bad"), lambda x: x.update(extra=True)):
            row = copy.deepcopy(fixture)
            mutate(row)
            self.assertFalse(module.verify_process_conformance(row, expected))

    def test_assembler_binds_retained_publication_and_verified_cases(self):
        session = {"sourceDigest": fixture["sourceDigest"], "runId": fixture["runId"], "profileId": "developer", "catalogProfileId": fixture["profileId"]}
        pointer = {"sourceCutDigest": fixture["sourceDigest"], "profileId": fixture["profileId"], "generationId": fixture["generation"], "bundleSha256": fixture["bundleSha256"]}
        publication = {"pointer": pointer, "generation": fixture["generation"], "bundleSha256": fixture["bundleSha256"], "processComponentSha256": fixture["componentSha256"]}
        actual = module.assemble_local_process_conformance(session, publication, fixture["cases"], fixture["nonce"], fixture["worker"])
        self.assertEqual(actual, fixture)
        for bad in (dict(session, sourceDigest="0" * 64), dict(session, catalogProfileId="other")):
            with self.assertRaises(ValueError): module.assemble_local_process_conformance(bad, publication, fixture["cases"], fixture["nonce"], fixture["worker"])
        with self.assertRaises(ValueError): module.assemble_local_process_conformance(session, publication, fixture["cases"][:-1], fixture["nonce"], fixture["worker"])

if __name__ == "__main__": unittest.main()
