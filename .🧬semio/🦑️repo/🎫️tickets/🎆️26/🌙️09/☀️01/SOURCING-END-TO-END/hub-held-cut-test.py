from pathlib import Path
import runpy
here=Path(__file__).parent
policy=runpy.run_path(str(here/"hub-held-cut-dec17.py"))
assert policy["CUT"]=="ddb5623e9f508a32c34cd84bfc80f428a3c12a0b61b7405257850a1f977c675c"
assert policy["attempt"]=="hub-held-cut-dec17"
assert policy["trace"].is_file()
print("held cut setup fixture passed")
