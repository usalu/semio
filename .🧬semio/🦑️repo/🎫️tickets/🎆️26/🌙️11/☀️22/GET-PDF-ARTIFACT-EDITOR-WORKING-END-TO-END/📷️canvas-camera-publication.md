# Canvas Camera Publication

The fresh PDF browser fit actions supplied host framing to Canvas2d. The host applied the local fit and queued a `setCamera` tick even though the PDF page window declares no such view action. The shell refused it, so the pending-camera queue never received an acknowledgement and later guest camera updates could be ignored. The live Canvas2d host, shell window hosting and PDF view source matched the frozen `2e5196` source snapshot byte-for-byte before this fix.

Each primary, extra and spawned window now supplies Canvas2d with eligibility from its own resolved declared view actions. An ineligible window still updates its local fit and presence, but does not queue or dispatch camera echoes; an ownership change clears both scheduled and unacknowledged echoes and allows the current guest camera to be adopted. Eligible windows retain the existing acknowledgement behavior. No PDF/Wasm source changed.

The language-neutral ownership vectors cover undeclared, own, foreign-window, app-roster and wrong-kind actions. The existing mounted Canvas2d jsdom suite passed 31/31, including initial fit without publication, subsequent authored camera adoption, owner changes before and after the debounce, and the existing declared-owner gesture/acknowledgement checks. Scoped `repo limits --strict` passed. A renderer build and the actual PDF browser view journey are still needed; no Cargo or product browser was started by this change.

The unsupported owner also adopts the guest camera when framing ends even if its coordinates equal the last pre-fit guest camera: a locally fitted camera can differ from those coordinates. The mounted regression exercises that unchanged-value transition; the full focused suite remained 31/31.
