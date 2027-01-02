# Photo drop manifest route

462 failed E0599: file_drop_payload_action is absent. Existing Rust and browser FileDropPort implementations discover command ids and have no payload-action override. The manifest now declares the existing importFramePayload mutation as a hidden command with the photo drop metadata, while importFrames remains the chooser. Its existing interactive-job classification updates both definitions. The data URL host effect therefore targets importFramePayload directly and retains the declared set limit.

A synthetic language-neutral fixture passed Bun/Ajv and the actual browser port/effect functions (1 test, 4 assertions). It does not execute binary ingress or verify the compiled Rust manifest. An inline Rust port test was added but not run. No heavy build was started.

## Browser acceptance

The ship harness already drops three sampled photos onto Frames and checks the count, but did not check selection for that drop. Added an explicitly opt-in photos-drop-fixture step using the existing 801-byte JPEG example, real browser File/DataTransfer events, a fresh document, the Frames window, a photo count, gallery card, detail selection and retained selection. The step does not run as part of the existing default matrix. Bun transpiler syntax check and JPEG start/end marker check passed. The browser case has not been run and does not yet assert decoded image pixels.
