# Viewer Browser Prerequisite Ordering

The Viewer controller accepts `--after-group TAG` and waits for the selected Firefox controller receipt before starting its preview. Only `complete status=0` and `grouped-firefox status=1` establish the prerequisite; all other terminal receipts fail. The candidate supplies `PROCESS_ACCEPTANCE_SOURCE_TAG`, and the controller verifies all installed publications against its own ready preview before mounting the Viewer. A failed verification records `activation-verification status=1` and does not mount.

Validation: `python3 test-viewer-copy-controller.py` passed eight tests, including pending and rejected receipts, order of preview and verification, and failure before mounting. No live cases were started or stopped.
