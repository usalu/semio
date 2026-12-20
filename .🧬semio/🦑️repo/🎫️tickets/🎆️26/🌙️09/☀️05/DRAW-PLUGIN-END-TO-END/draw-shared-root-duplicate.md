# Shared Root Duplicate

The descriptor emitter failed with E0201 because the shared-root retained clone implementation declared `advance_captured_into` twice. The bodies were identical except for a local binding name; one was removed, leaving the Receive-mode selected-source handling and separate Recover-mode implementation unchanged. The coordinated standard launch will verify compilation on a fresh capture.
