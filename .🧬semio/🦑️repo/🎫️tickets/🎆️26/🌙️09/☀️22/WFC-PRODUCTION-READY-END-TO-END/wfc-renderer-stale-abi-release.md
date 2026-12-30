# WFC Wasm renderer and clipboard release recovery

The sealed `8f04fd557be47d1558fe17a0d76e0b4de64eb91359697dea157051bcccec10cb` release ended exit 1 after the second pass reported 924 units and zero links. The first pass retained 851 admitted units while the same-source retry processed the rest. The two compiler errors were verified in `20261228T053837076Z-38054-omm0l6` and `20261228T053842517Z-38218-wvbxl0`.

The Wasm renderer called a retired quarantine step constant. Replacing the spelling alone would wrongly make progressing work terminal. The fixed live renderer follows the existing elapsed-time contract. Progressing slow opportunities are recorded, fitting work resets both counters, and only sustained slow work without progress fails. UI batch flush and cancelled previews are accounted for. The existing six neutral cases were checked independently, including 200 progressing overruns and terminal no-progress after 125 samples of 40 ms. The next release is the actual Rust verification.

The declaration surface called `.map_err()` on the held editor trait's infallible `PastePlacement`. The current shared trait already returns `Result<PastePlacement, ClipboardError>` and the default produces `Ok(placement)`. The unchanged clipboard caller and all five enumerated current implementations agree with the live trait (`20261228T053859929Z-38603-jndrdj`). No clipboard patch or compatibility adapter was needed.

| File | Prior seal SHA-256 | Live SHA-256 before new capture |
| --- | --- | --- |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs` | `4f6bb7c9f64b38cb94e53bef31075060e268e9eaf98af94be79a478e25955d9e` | `b4a0eb4527114bee4b3ca2eb67af8a8a55b750233725b28cfa58bbe3e9b5fb63` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📋️clipboard/🦀️.rs` | `646df28f7a3c6c209407c4634a2220ca7c2ccf6a0477f6552e6f4e291c0b840d` | `646df28f7a3c6c209407c4634a2220ca7c2ccf6a0477f6552e6f4e291c0b840d` |
| `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🎚️present-cursor-and-helpers/🦀️.rs` | `8e604d5939ebc8bd03fbc163f0a10cb1664078e2a916445011652520b2706674` | `1639a31781bf19c2da7ce5275d25049d315f71b0ee9646f5cb1311f3c457f135` |
| `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🧷️prepared-upload-and-present-steps/🦀️.rs` | `0b5519197c5bd3f837c34becc51398d11ef985c0c47f22029e02e5cf6371588a` | `8e88aadc80c05f7f93a508bac321805a98605ee00cb6aa4b8a87a59b1b1b9969` |

Started a fresh normal sealed release after both live changes were available. Its log is `🗑️generated/native-wfc-release-dec28-fresh-renderer.log`. Neither the failed retained seal nor the staged Pages package was edited.

The new seal is `df32a9e62a3a1b26c93fc5bda2ae65b2635e6f32310332707e922e3936252855` (203,822 files). Independent hashing verified all four table rows are exact in this seal, including both renderer fixes and the updated clipboard trait (`20261228T055229410Z-39862-ztubm1`). The narrow diff check also passed (`20261228T054127559Z-53112-q1v8f2`). The native storage commitment released without intervention before capture. The previous working Pages receipt and its CNAME and README still match the earlier staged state (`20261228T054818112Z-6083-u81tgd`).
