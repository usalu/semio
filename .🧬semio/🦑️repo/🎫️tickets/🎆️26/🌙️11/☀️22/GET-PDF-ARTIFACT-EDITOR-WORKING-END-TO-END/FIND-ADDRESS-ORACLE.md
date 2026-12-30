# Find replacement address fixture

The neutral vectors use zero-based page indices, independently of any product wire encoding. The generated two-page source has identical text on both pages. Valid addresses change exactly the designated page; both cross-page mismatches are rejected and preserve both pages. The fixture oracle uses PyMuPDF to generate and alter PDFs and both PyMuPDF and pypdf to verify their text. It models the expected guard; it does not exercise the product parser or replay. Generated PDFs live under 🗑️generated/find-address.

Strict replay payload vectors and a Python duplicate-key-aware JSON oracle are in `find-strict-payload-vectors.json` and `find-strict-payload-oracle.py`. The object string is a neutral placeholder: address grammar and ownership remain covered separately. The empty replacement deletes text only on the first fixture page, verified independently by both readers. This is a contract oracle, not the native parser.
