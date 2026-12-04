#!/usr/bin/env python3
"""🧪 Verify renderer input pinning and stage checks with isolated sources."""
import hashlib
import json
from pathlib import Path
import tempfile
import unittest
import renderer_evidence as evidence

T=Path(__file__).resolve().parent
class RendererInputsTest(unittest.TestCase):
 def test_workspace_root(self):
  self.assertEqual(evidence.WORKSPACE,T.parents[6])
 def test_manifest_and_source_drift(self):
  generated=T/'🗑️generated';generated.mkdir(exist_ok=True)
  with tempfile.TemporaryDirectory(dir=generated) as d:
   scratch=Path(d)
   source=scratch/'schema.ts';source.write_text('fixture')
   paths=[*(evidence.WORKSPACE/name for name in evidence.MODULES),source]
   inputs={path.relative_to(evidence.WORKSPACE).as_posix():hashlib.sha256(path.read_bytes()).hexdigest() for path in paths}
   manifest=scratch/'manifest.json';manifest.write_text(json.dumps(inputs,ensure_ascii=False));digest=evidence.verify_inputs(manifest)
   source.write_text('drift')
   with self.assertRaisesRegex(ValueError,'renderer source changed'):evidence.verify_inputs(manifest,digest)
   source.write_text('fixture');manifest.write_text(manifest.read_text()+' ')
   with self.assertRaisesRegex(ValueError,'renderer manifest changed'):evidence.verify_inputs(manifest,digest)
 def test_grouped_boundaries_require_pinned_manifest(self):
  source=(T/'run-grouped-browser-acceptance.sh').read_text()
  self.assertIn('verify_renderer_inputs()',source)
  self.assertIn('--renderer-manifest-sha256',source)
  self.assertIn('PROCESS_RENDERER_PROOF_SHA256',source)
  self.assertIn('verify_renderer_inputs || exit 1',source)

if __name__=='__main__':unittest.main()
