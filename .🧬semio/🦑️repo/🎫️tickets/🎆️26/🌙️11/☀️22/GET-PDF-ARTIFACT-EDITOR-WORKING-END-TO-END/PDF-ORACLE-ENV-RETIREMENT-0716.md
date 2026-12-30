# Retired redundant PDF test environment

The old generated `p` virtual environment used Python 3.14.4 with PyMuPDF 1.26.7, cffi 2.1.1, cryptography 51.0.1, fontTools 4.63.0, pycparser 3.12 and pypdf 7.3.1. Those are sufficient pins to recreate the prior environment if a historical result requires it. This was generated dependency storage, with no authored inputs or evidence files.

The production sweep script now honors an explicitly provided `PDF_ACCEPTANCE_PYTHON`, uses the existing `oracle-venv` if available, and otherwise leaves the shared Python tool selector to provision the declared dependencies. The current isolated environment has PyMuPDF 1.26.7, cffi 2.1.1, cryptography 51.0.1, fontTools 4.69.1, pycparser 3.12 and pypdf 7.4.2. It had already passed the two-reader wide Save and protected Open checks. The archived reports that mention `p/bin/python` describe older runs.

The production wrapper passed shell syntax checking and the current Python separately imported both PDF readers, fontTools and cryptography. Both pre-retirement and renamed-path process checks found no held file. The old directory was removed. Its private file allocation summed to 91,287,552 bytes, while the contemporaneous system free-space sample rose by just 94,208 bytes during an active build. The direct observed delta is the measured free-space change.
