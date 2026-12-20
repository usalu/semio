# MCP Live Source Drift

The admitted native host build `20261220T220923174Z-35092-l296w7` reported the run-handler source changed from admitted SHA-256 `24edf460ae7aa0683d0e65fff79bd9e3d4b00ac9be066a14e6141e1b15077f23` to `fc67e2b01998e598ba30cd28dd7ceab3aba3bbaba6f234339e16107bbe66e37d`. A live read at 22:48:02 confirmed the latter digest and 19,064 bytes; a second read at 22:48:13 returned `d18d0c73109e47383122d6d9eff39ed4c8f3daa929be0554f409a720fec34702`, 20,586 bytes and a newer modification time. This establishes additional actual live source change during the retry, rather than only an old cached observation.

The newer source still declares `InferenceCallRequest` with retained policy, revision, document generation, cancellation identity, work units and elapsed limit, and retains `run_guest_inference`; this is a source inspection, not a compile or semantic verification. The build advanced automatically to attempt 4 of 120. No service or replica was changed.
