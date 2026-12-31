# Nest 3D tool membership

The managed descriptor diagnostic over the retained Cargo component failed because `fill-volume` was registered in the 3D editor but absent from every mode. The edit mode now references the existing fill tool alongside nest, transform and measure; its definition and resident execution are unchanged.

The source-driven `nest3d-mode-tools.py` checks the language-neutral `nest3d-mode-tools.json` roster against actual Rust declarations and the edit mode using SQLite set differences. It failed before the change with `registered minus mode = fill-volume` and passes afterward. This check also finds no other unreferenced tool in the current four-tool 3D assembly. It is not a Rust compile or complete descriptor verification.

The diagnostic used the same managed emitter and retained Cargo component, under a 2048 MB repo capacity grant; native staging copies that component into the linked location. Its transcript is in `🗑️generated/descriptor-raw-w3aP2kp/emitter.log`. No release was started.
