"""🧪 Check the CAD root gate is wired to real trusted publication and two authenticated plans."""
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[7]
ENTRY = ROOT / "🌎️hub/🧪️tests/🤝️two-client-document/🟦️.ts"
SUBJECT = ROOT / "🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🟦️.ts"

class CadRootSource(unittest.TestCase):
    def test_real_gate_is_registered(self):
        self.assertIn("cad-authenticated-root", ENTRY.read_text())
        source = SUBJECT.read_text()
        for required in ("trustedBootstrapSelectPackages(\"cad\")", "withBuiltLocalHubHostV1", "withPublishedIsolatedTrustedCatalogV1", "artifactAuthority", "parseDocumentOpenPlanV1", "socket-grants", "openSocket", "checkpoint", "descriptorDigestV1"):
            self.assertIn(required, source)
        close = source.index("sockets[1]!.socket.close()")
        reload = source.index("await openPlan(tokenB, 1, \"cad-root-1-reload\")")
        verify = source.index("expect(cadReloadMatchesV1(")
        session = source.index("reloaded CAD root Session")
        self.assertLess(close, reload)
        self.assertLess(reload, verify)
        self.assertLess(verify, session)
        self.assertNotIn("publish_openable_document_for_test", source)
        publication = (ROOT / "🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🟦️.ts").read_text()
        self.assertNotIn("export async function publishTrustedBootstrapCurrent", publication)
        self.assertIn("withLocalHubHostCandidateV1(host,phaseControl", publication)
        self.assertIn("withMaterializedTrustedCatalogBundleV1(candidate,context.control", publication)
        self.assertIn("publishTrustedBootstrapCurrent(candidate,actual,receipt", publication)
        runner = (ROOT / "🌎️hub/🧪️testing/🎛️run/🟦️.ts").read_text()
        self.assertIn('HUB_CAD_ROOT_E2E:request.scenario==="two-client-document"', runner)
        self.assertIn('componentProfile: "release"', (ROOT / "🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts").read_text())

if __name__ == "__main__":
    unittest.main()
