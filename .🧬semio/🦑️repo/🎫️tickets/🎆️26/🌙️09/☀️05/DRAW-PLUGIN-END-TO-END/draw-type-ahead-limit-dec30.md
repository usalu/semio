# Preserve refused Draw type-ahead

When the editor arrived with a byte limit smaller than text typed during its opening, the old handoff emptied the buffer, inserted the text into the visible textarea, and reported refusal without updating the draft. The mounted regression reproduced the visible/draft mismatch.

The editor now checks the full insertion before taking the buffer. Refused text stays visible and copyable with English and German guidance; the editor retains its last accepted value. Copying does not close the editor, and An explicit Discard button and Escape from the recovery controls discard the buffer and return focus to the editor. Accepted handoffs retain their existing behavior.

Validation: type-ahead and text-overlay mounted suites passed 25/25. The neutral fixture includes multibyte text and a byte limit; SQLite independently verifies the byte-count refusal. The regression exercises focus, copying and dismissal in a DOM harness, not a live browser/device.
