from pathlib import Path
import sys
ticket=Path(__file__).parent
original=ticket/'check-canvas-source-succession-held-linked-dec13.py'
script=original.read_text().replace('check-canvas-source-succession-held-dec13.rs','check-canvas-live-present-reserve-refusal-dec13.rs')
sys.argv=[str(original),'wgpu-mounted-canvas-read-only-press-checked-candidate-dec13','--link-caller']
exec(compile(script,str(original),'exec'),{'__file__':str(original)})
