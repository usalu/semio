# Published mesh import acceptance

Chrome run `20261227T151256312Z-45825-qpb974` passed against the Pages candidate whose receipt SHA-256 is `c24df492f2c0eb7a6881b57db096a867eef791ad9480e1ca61abc3540e18fe0c`. Both Block 3D and 5D used the actual file picker to import the triangle OBJ. The test decoded the projected GLB positions, checked the new scene instance and then submitted a malformed OBJ. Both applications displayed the authored refusal and retained exactly the same mesh and instance records.

The original test missed the refusal because it was displayed and dismissed before the file-picker operation returned. The helper now observes DOM changes before choosing the invalid file and checks the recorded message. No production source was changed. The server also logged a request for `/🧾️packed.json` returning 404; this did not prevent either scenario from passing.

Run with `repo tools exec --light python -- '<ticket>/🐍️verify-pages-candidate.py' '<ticket>/🗑️generated/site' --channel chrome --scenario mesh`.
