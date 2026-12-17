"""🧪 Verify the retained Canvas ingress and original-effect ownership barriers."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile
import json, unittest

ticket=Path(__file__).parent
stage=ticket/"🗑️generated/wgpu-twelve-stage-composed-dec13.zip"
installer=ticket/"🗑️generated/wgpu-canvas-mounted-payload-install-dec13.zip"
def get(z,ending):
 paths=[p for p in json.loads(z.read("stage.json"))["bases"] if p.endswith(ending)]
 assert len(paths)==1,ending
 return z.read("tree/"+paths[0]).decode()
assert sha256(stage.read_bytes()).hexdigest()=="d309c6a9c9b72b4486274a651600863646cd6e05f9898e734f39708b2c39813e"
assert sha256(installer.read_bytes()).hexdigest()=="22170fe827417473d02a1c37bd797ed2fab37bad449237a3b2090261a2b997a1"
with ZipFile(stage) as z:
 engine=get(z,"frame-into-step-and-frame/🦀️.rs")
 traits=get(z,"📨️scene_slots/🦀️.rs")
 host=get(z,"scene-interaction/🦀️.rs")
 document=get(z,"retained-document-consumer/🦀️.rs")
 panel=get(z,"🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs")
with ZipFile(installer) as z:
 install=get(z,"scene-interaction/🦀️.rs")

class IngressEvidence(unittest.TestCase):
 def test_retained_dispatch_loans_only_grant(self):
  self.assertIn("host.paint_retained_slot_step(&slot",engine)
  self.assertIn("&mut frame.candidate, atlas, icons, grant, progress)",engine)
  self.assertIn("grant: RetainedCloneGrant, progress: &mut RetainedCloneProgress",traits)
 def test_legacy_fallback_covers_managed_canvas(self):
  self.assertIn("return self.paint_slot_step(slot, cursor, draw, atlas, icons);",host)
  self.assertIn("SurfaceKind::Canvas2d",host)
 def test_original_effect_not_derivable_from_loan(self):
  self.assertIn("let grant = step.retained_grant();",document)
  self.assertIn("step.consume_retained(receipt)",document)
  self.assertIn("effect: &mut semio_framework_value::RetainedAllocationEffect<'_>",install)
  self.assertIn("effect.performed(",install)
  self.assertNotIn("install_mounted_canvas_payload(",document)
 def test_cursor_reset_would_drop_private_producer(self):
  self.assertEqual(panel.count("cursor.document = UiDocumentFrameCursor::default();"),6)
  block=document.split("pub struct UiDocumentFrameCursor {",1)[1].split("\n}",1)[0]
  self.assertNotIn("CanvasMounted",block)
  self.assertNotIn("close_step",block)
 def test_output_retires_only_already_installed(self):
  self.assertIn("retire_scene_output(frame, grant, progress)",engine)
  self.assertIn("let Some(payload) = incoming.as_deref()",install)
  self.assertIn("target.slots[target.len] = incoming.take()",install)

if __name__=="__main__":unittest.main()
