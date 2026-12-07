# Native WGPU Layout clipboard publication

## Source and verification at 07:38 UTC

Layout Copy and Cut return a platform-neutral ClipboardWrite effect. The WGPU Shell retains the full fragment in the workspace so app Paste keeps schema, provenance, placement and Pack. Host publication uses only the fragment's text. The native write stage keeps the operation, generation and causal epoch of the actual checked-out runtime dispatch. Its copy is capped by the kernel's Clipboard limit, funded by the original work grant, and advanced through short UTF-8 pages. It submits one owned string to the renderer's existing native worker. Runtime presenter restoration and recovery now keep the originating interaction until clipboard ownership has settled or closed.

The Rust UTF-8 page implementation passed a standalone native test using four shared fixture rows. An independent JavaScript TextEncoder implementation matched all four. This covers empty text, combining marks, emoji, and multibyte page boundaries. Pinned rustfmt parsed the native stage, its wiring and the authored runtime fixture. The runtime fixture covers foreign caller rejection, exactly one publication, and partial copy retirement. The full runtime fixture and actual operating-system write still need executable integration verification.

## Remaining platform and command paths

WGPU browser platform publication uses a separate host-I/O bridge. React browser clipboard behavior has a dedicated editor journey. It is still awaiting the live Clipboard job and a fresh browser publication.

The native worker already writes through the existing platform adapter. Its read entry explicitly refuses because the bounded platform recipient has not been implemented. The macOS AppKit header exposes whole-object read calls. A bounded external read needs an isolation strategy there. Windows delayed rendering, X11 selection transfers and Wayland pipes each require separate deadline and bounded-transfer verification. Current Layout Paste in WGPU still resolves the workspace fragment.

The replacement browser build uses sealed source `d4864652baa7`, captured before these native-only Shell changes. It passed managed source admission and Rust compilation is underway. No second compiler was added for native Shell while the browser and Viewer builds are using the broker.

## Native clipboard ingress and held effects at 07:46 UTC

The WGPU worker's clipboard text outcome now borrows all pages of the sealed payload. Interpreter consumption accepts short funded slices, keeps partial UTF-8 scalars across slice and page boundaries, and holds the copied value until a delivery grant is available. It rejects malformed and incomplete UTF-8. An output with no text is distinct from a text outcome containing an empty string. RGBA remains separately typed.

The exact streaming decoder passed both standalone Rust tests. The shared corpus covers eight cases including a BOM, a NUL, multibyte page boundaries and invalid Unicode. JavaScript TextDecoder independently matched all eight. A second Rust test compared 46,080 deterministic split cases with the standard library's UTF-8 validator. Pinned rustfmt parsed the host and Interpreter changes, and their scoped diff check passed. The full native host crate and runtime still require type and integration checks. Native platform read still returns its existing refusal. The bounded worker producer and platform recipient are the remaining read dependencies.

Held native clipboard effects now keep the original iterator allocation in a fixed continuation. A held write waits for a live deferred operation to own the worker request. It preserves the originating document session and stops the drain until publication settles, so a later write cannot overtake it. The authored tests cover two ordered writes and stale-session rejection. They have not run. Funded retention and retirement of the small origin strings, the iterator allocation, and replaced workspace fragments still need verification and implementation.

The replacement browser build remains active on sealed source `d4864652baa7`. Its initial staging includes none of this native-only work. At 07:45 UTC the builder reported 756 compiled units and 228 reused units with no staged component yet.

## macOS platform reader at 07:59 UTC

The native WGPU worker now has a macOS platform recipient in source. The actual renderer registers its executable at startup. A clipboard request starts that executable in a one-shot helper mode before normal renderer startup. A fixed nonblocking pipe carries the response, and the worker retains the PID and read descriptor until the process exits or is cancelled and reaped. The child starts with an empty environment and closes unrelated inherited descriptors. Standalone and companion test entrypoints keep the platform reader unavailable unless they register the real helper.

The native helper asks AppKit for the exact text flavor. It caps its own address space relative to its post-exec baseline before asking AppKit for data. The helper also enforces the kernel's 1 MiB text limit and emits distinct outcomes for absent and present-empty text. A synthetic cap probe showed that setting a small absolute limit on this host returned EINVAL because the process already had about 500 GB of virtual reservations. A fresh native child successfully installed a relative allowance of 64 MiB, encoded a synthetic AppKit string and rejected a new virtual mapping of 128 MiB. The approach follows the Darwin behavior for existing VM maps and avoids the type fallback of the stock pbpaste command. [Apple XNU resource enforcement](https://raw.githubusercontent.com/apple-oss-distributions/xnu/main/bsd/kern/kern_resource.c) · [Apple pbpaste manual mirrored by FreeBSD](https://man.freebsd.org/cgi/man.cgi?manpath=macOS+13.6.5&query=pbcopy&sektion=1)

Four focused native tests passed on this Mac. They covered AppKit Unicode conversion under the relative cap, exact tagged bytes for absent, empty, Unicode and oversized responses, nonblocking fragmented output, and cancellation and reaping of the owned child. Tests used synthetic inputs and did not query or change the actual pasteboard. Pinned rustfmt parsed the host and renderer integration. Managed host compilation and actual application Paste still need verification. Layout's app-level Paste still resolves its workspace fragment. The new platform recipient is available to the worker before routing external text into that command. Windows and Linux platform readers remain separate work.

The sealed browser build has compiled 1,114 units and reused 228, with no staged component by 07:58 UTC. It predates the native platform changes. The watcher still owns browser publication and the four named Chromium journeys.

## Paste command routing at 08:06 UTC

The WGPU command binder now accepts system text carried by an exact app Paste invocation. It preserves an explicitly supplied fragment. When system text is empty, absent, or equivalent to the workspace text lane after the existing newline normalization, it retains the rich fragment including Pack bytes. Otherwise it moves the exact text into a plain-text fragment, with the original command address and placement retained. It removes the transport field before the guest call and rejects oversized or invalid transport values.

The browser's real selector and the native Rust comparator agreed on seven shared fixtures for Unicode, NUL, newline normalization, and distinct text. The WGPU Shell fixture additionally checks the rich Pack lane, explicit window/anchor, and plain-text envelope. That full native fixture has not executed. Layout currently accepts its typed 2D/design fragment and reports a mismatch for generic plain text. The system reader is also still waiting for a source-bound command continuation that captures the actual window lifetime and settles the async command receipt only after the guest invocation.

## Native Paste resumption at 08:22 UTC

The native Shell now parks a Paste that has no explicit fragment when the registered platform reader is available. The retained request owns the exact app command, its projected ViewModel, and the initiating session instance and surface generation. Runtime apply admits one generation-tagged InputState recipient under the dispatch source, drives the existing Clipboard worker, moves its result and closes the slot before re-entering the guest command. The direct-event and deferred-action paths both carry the original cursor through the second async callback. The deferred path holds its receipt until the guest result.

The return path checks the exact active session and surface again. Stale results stay in original custody for retirement, including a target that becomes stale between dispatch and async resumption. A platform read fault surfaces a refusal before guest dispatch. Missing or empty successful system text follows the existing workspace fallback. Equivalent text retains the rich workspace fragment. Clipboard closure drains the worker before retiring the request and its receipt. InputState's result transfer and the request's fixed metadata have separate copy allowances under the same retained grant. Presenter reclaims returned execution storage before reserving the second callback.

Current source passed pinned Rust syntax parsing and a scoped diff check. The recipient fixture and the Shell fixture are authored and still need native execution. The Shell fixture checks generation replacement, exact command/placement retention, and identity of the moved result text. The generic guest invocation still takes ownership at async handoff under the existing guest-command lifecycle. Its cancellation and retirement after the guest crossing need executable proof. The macOS platform helper and function-level clipboard tests passed earlier. Native Layout plain external text still has the existing media-kind refusal. Windows and Linux platform readers and the final all-target user journeys remain open.

The corrected browser build uses sealed source `0b711299094b` and is still compiling. The browser run owns its own exact HTTP publication verifier. The native Viewer Page test continues against its earlier sealed source.

## Guest-call custody at 08:29 UTC

The native Paste request now remains owned by the runtime callback across the asynchronous guest call. It holds the original invocation, the initiating view, and the serialized command wire. The guest borrows that wire. Direct dispatch returns the request to the original interaction during completion or Drop. The deferred dispatcher returns it on handback and during abandoned-frame recovery. A one-shot dispatch marker prevents resubmission if the guest call has already started. Runtime apply then retires the returned payload using the source's retained-work grants. App command replies still use the same history, effects, and mutation application path.

The Shell regression now covers one-shot preparation, moved text identity, exact window and anchor preservation, and paid request retirement. A separate runtime regression checks that cancelling a deferred clipboard callback returns the same request allocation to the original interaction before retirement. Both are authored and syntax-checked. They have not run. The new ownership behavior still needs native type checking and executable cancellation coverage, including what happens if the guest already accepted the command when its callback is cancelled.

The browser build on sealed source `0b711299094b` and the earlier native Viewer run both remain active. At 08:27 UTC the broker reported six active entries, approximately 1.6 GiB spare and 29.9 GiB disk free. No third heavy build was started while those two paths compile.

## Browser Clipboard window custody

The `clipboard-window` journey starts Paste from Blueprint's context menu with Blueprint on Page 1 and Preview on Page 2. It pauses the response from a real Chromium Clipboard API read, changes focus to Preview, then releases the exact text that Chromium returned. Acceptance requires the copied image to appear on Page 1 and Page 2's rows to match their prior IDs and content. The separate `clipboard` journey continues to verify keyboard shortcuts, Cut undo, and editable text behavior.

The React shell currently resolves its dispatch window before awaiting clipboard text and later publishes through that captured window. The new journey verifies this source ordering at runtime. Both named plans and the browser runner syntax passed. The managed clipboard queue waits for the earlier supplemental browser run and the exact successful build receipt. It is not a native Windows or Linux clipboard witness.

## Delayed Clipboard owner retirement

The React shell now captures the target's effect owner and mounted window before awaiting clipboard text. On resolution it refuses the Paste if the original document owner changed or the window disappeared. A focus-only change still uses the original window. The retained fragment is taken alongside the request, so later input cannot substitute another retained copy through the asynchronous response.

Three executable Bun tests passed against the actual clipboard read helper using delayed results for document replacement, window closure and focus change. The full command-funnel fixture uses the same three cases. Its managed Vitest process exited with signal 143 before producing results. Bun parsed the changed funnel and its test source. Chromium acceptance remains on the verified publication queue.

## Browser mount lifetime

The React Shell takes a clipboard command's window from its input entry at submission. The queued command checks the same window mount before dispatch. The browser read checks that mount and the existing document owner again after the asynchronous result. Switching focus to a different mounted window preserves the input's target. Closing and reopening the same window ID changes its mount token, which refuses work submitted by the earlier mount. Tokens follow committed layout membership.

Five focused tests over the actual read, mount, and clipboard queue helpers passed, with nine assertions. An independent SQLite oracle reproduced four lifecycle outcomes. Eight renderer TypeScript files passed syntax parsing and the scoped whitespace check passed. The full command-funnel fixture and React browser run remain pending.

The browser build still uses its existing sealed artifact inputs. Its last compilation unit moved from fleet to local execution by 11:47 CET. The queued journeys continue to follow that same build receipt.

## Blueprint close and reopen journey

A read-only audit confirmed the mount ref reaches the shell action and found two edges. Clipboard work submitted for an already unmounted named window could inherit a later mount, and a mode-local command named Copy, Cut or Paste could acquire a workspace clipboard focus override. The mount capture now rejects a missing named origin. Only the canonical workspace clipboard route freezes the submission focus and dialog origin. The focused suite now passes six tests and twelve assertions.

The command palette's window rows previously used template drop when their window was closed. That dispatch had no display-owner key and did not open the window. The rows now use the existing typed Focus Window action for the focused app. That route reopens the base window with its declared identity and moves keyboard focus into it. Existing instances keep their identity.

The `clipboard-remount` Chromium journey holds the real clipboard read open, closes Blueprint through its dock, reopens it through the command palette, and releases the read. It requires an owner-mismatch outcome for the retired input and confirms the artifact frame list was unchanged before exercising a new Paste. The driver plan, TypeScript syntax and scoped whitespace checks passed. The browser test has yet to run on the updated shell.
