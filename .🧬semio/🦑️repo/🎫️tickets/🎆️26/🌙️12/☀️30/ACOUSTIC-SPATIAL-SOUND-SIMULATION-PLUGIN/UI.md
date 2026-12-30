# Acoustic interface

The static browser interface connects the shared scene simulation and audio player. It includes a localized English/German room editor, per-band boundary absorption, multiple sources and listeners, a draggable plan with first-order paths, metrics and a frequency graph, playback controls and project/impulse-response export. Project changes are persisted as local events.

Verification: `repo tools exec --light node -- --test '✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/app.test.mjs'` validates an engine-backed initial render, a persisted dimension edit and language switching.

The interface also displays C50/C80, arrival time and diffuse energy, plots direct and reflected arrivals, exports all pair analytics as CSV, and indicates listener heading. Form focus is restored after edits and drag updates share a single simulation result. The UI test exercises analytics and CSV export.

Room and indicative material presets, undo and redo, bounded local history, and unavailable-storage feedback are implemented. UI tests cover preset selection and history navigation.

Added a dependency-free 3D room preview with pointer, touch, and keyboard orbit, bounded zoom, all sources and listeners, selected pair and heading, and ordered reflection paths; 2D plan remains available. The UI test exercises 3D projection and paths.

Added localized path inspection with ordered surfaces, arrival, distance, energy and highlighting in 2D and 3D. UI tests cover direct and second-order selection.

Added a shared-model time-domain energy-decay chart with broadband and octave selection and EDT/T20/T30 descriptions. Playback scope selects the current source or all sources at the current listener for audio and WAV; dry mode explains its scope independence. UI integration tests pass.

Added a progressive cancellable worker coverage map for selected source, listening height, direct level, DRR and C50, with keyboard cell inspection, generation guards and bounded cache. Coverage controller tests exercise progress, stale results, cancellation and caching.

Responsive fixture probe: Chromium and WebKit, English and German, all four viewport widths passed with no overflow, clipped focus controls, missing focus outlines or page errors (run 20261230T053521231Z-63811-bzn52u). The initial Chromium probe reproduced 320 px arrival-control overflow and clipped coverage-control focus (run 20261230T053202873Z-52140-91ioms). The arrival strip now wraps; horizontal control strips scroll focused children into view. Eyring/Sabine octave and CSV presentation passed the app regression (run 20261230T053442377Z-61432-h9pe6m).

Planned pointer hardening: capture the initiating pointer on the stable app root for room and orbit gestures, ignore other pointers, commit ordinary drags on release, and cancel/restore room movement on Escape, pointer cancellation or unexpected capture loss. Verify mouse movement and cancellation in Chromium and WebKit.

Pointer hardening implemented. Chromium and WebKit pass ordinary persisted mouse drags, release outside the viewport, unrelated-pointer isolation, Escape, pointer cancellation and lost-capture rollback, plus orbit cancellation (run 20261230T055033834Z-17263-thoozo). App unit test passed (run 20261230T055045885Z-17962-jc0qko).

Chromium A/B WAV equality investigation: repeated identical HRTF renders differed by one 16-bit LSB in one of 94,148 samples (RMS difference 0.0033 LSB), while a 90° turn changed the response by max 4,552 LSB and RMS 48.33 LSB; WebKit repeats were exact (PCM probe run 20261230T055224248Z-23491-ymn7ad). Verifier now requires identical WAV format and length, restored-reference max error ≤2 LSB and RMS <0.1 LSB, and turned-listener max >32 LSB and RMS >1 LSB. Full staged-site Chromium and WebKit harnesses pass (runs 20261230T055346252Z-28340-h0xnvw and 20261230T055358939Z-29053-cobyun).

Guided setup audit found existing complete room controls but no setup sequence. Added an initially closed, optional EN/DE five-step disclosure linking to existing dimensions, surfaces, source, listener and audio controls. Links open relevant sections and move focus without editing the room; the disclosure stays open across room edits. Dedicated Chromium/WebKit keyboard acceptance at 320 and 1280 px in both languages passed, including focus outlines and no navigation edits (run 20261230T055706501Z-40632-j33wng). App tests passed (run 20261230T055718014Z-41461-sf2dkq).

Higher-order specular UI: optional selected-pair analysis, order 2–40 (default 24), interior gating, progressive cancellable worker, broadband and octave C50/C80/D50/DRR/Ts, and completed-result CSV. It does not replace hybrid analysis or audio; unrelated view changes retain results, while selected room/pair/order changes invalidate them. Browser acceptance including independently parsed CSV passed Chromium/WebKit, EN/DE and 320/1280 px on source (run 20261230T060549920Z-70186-fcgyas) and staged site (run 20261230T060611104Z-71508-liphhr).

Decay inspection: localized native time slider and cursor expose the shared sampler’s time and dB, preserve normalized position across band changes, and disclose the plot’s −60 dB floor. Keyboard and touch acceptance in Chromium/WebKit, EN/DE, 320/1280 px passed with independently checked sampler values and no room mutations (run 20261230T061220412Z-92325-4nizrc). App unit test passed (run 20261230T061146171Z-90363-96vfux).

Imported clip keyboard audit reproduced focus loss after one seek on source and staged Chromium/WebKit at desktop and mobile (run 20261230T061851950Z-14111-fs0ad0). Added focus restoration for position and loop controls; repeated keyboard seeks while paused/playing and loop toggles while playing pass Chromium/WebKit EN/1280 and DE/320 (run 20261230T062008066Z-18116-i0qw74).

Clip focus race follow-up: the prior staged build replaced the focused native range during seek (identity regression run 20261230T062450262Z-34678-b6nyrc), explaining intermittent WebKit focus loss despite refocusing. Seek and loop restarts now update player controls in place, preserving input identity through asynchronous playback. Repeated keyboard stress passed Chromium/WebKit at desktop/mobile (runs 20261230T062356745Z-30994-8a1kxp and 20261230T062408308Z-31772-osr6i9); existing clip transport acceptance passed (run 20261230T062417812Z-32364-wht6x6).

Firefox diagnosis: staged same-origin test timed out at main-view convergence (run 20261230T062609586Z-38800-01x012); the two visible views showed different widths at the same localStorage revision, so it was not safe to treat this as only background animation-frame polling. The authoritative journal is being moved to IndexedDB. Browser harness now uses a shared test-only ledger reader and native readwrite-transaction contention. The isolated Firefox home `🗑️generated/firefox-home-COycdB` retains empty OS-protected `Downloads` and `Library/Application Support` directories after normal cleanup returned EACCES; no permission workaround was attempted.

IndexedDB journal verification: the original Firefox timeout was at main-view convergence; competing localStorage revisions could leave different widths. The revised full harness holds a native readwrite transaction, issues competing edits, compares the authoritative ledger from both pages, and checks convergence using timer polling. Source Chromium and Firefox passed (runs 20261230T063041192Z-54092-2wxdoy and 20261230T063102469Z-55456-byhhgv); staged Firefox passed using the already scoped home (run 20261230T063220241Z-61022-n88slu). The second scoped home `🗑️generated/firefox-home-sUP5wS` also had normal cleanup blocked by EACCES; after reuse it contains no browser profile files, only OS-created .localized metadata in protected Library/Downloads directories. Guide, decay, pointer and specular probes were migrated to the test-only IndexedDB reader and all passed against source.

Read-only accessibility audit: source and staged Chromium/WebKit snapshots show both source and listener coordinate spinbuttons exposed identically as X · m (likewise Y/Z), with unnamed parent sections. This makes source/listener coordinates indistinguishable in screen-reader form navigation (run 20261230T063405551Z-67456-5eevk9). Proposed localized object-type/index/axis/unit names and labelled sections; no app changes in this audit.

Coordinate accessibility fix: all source/listener X/Y/Z inputs now expose localized object type, selected index, axis and visible unit, and each section is labelled by its heading. Detached Chromium/WebKit regression verifies distinct accessible names, selection updates, keyboard editing and focus at desktop/mobile (run 20261230T063605299Z-74701-4v9556); app tests pass (run 20261230T063615587Z-75379-b50ntt).

Saved-reference decay overlay: optional same-band comparison uses a common time axis, direct-arrival alignment and normalization, solid/dashed labelled curves, and a dual readout sampled from the existing model. Fallback pair selection is disclosed. Chromium/WebKit, EN/DE, 320/1280 px acceptance passed (run 20261230T064439669Z-6951-b8vplm); the single-curve inspection regression passed (run 20261230T064455255Z-8105-hmb3fg).

The decay-comparison acceptance now computes its oracle in Node from the workspace engine, so bundled sites need not expose engine.mjs. The unchanged behavioral checks pass against the staged site in Chromium/WebKit, EN/DE and 320/1280 px (run 20261230T065113814Z-32870-8f4qfd).

A/B recovery audit: existing octave table already exposes both RT60 estimates per band, so no duplicate readout was added. The A/B reference could instead be overwritten or removed without recovery. Added a bounded, tab-local one-step reference undo with session-storage persistence and in-memory fallback; room journal remains unchanged, audition selection is restored appropriately, and a sequential conflicting reference from another tab is not overwritten. Chromium/WebKit acceptance covers capture, removal, reload, tab isolation, session quota failure, audition and conflict (run 20261230T065810354Z-63071-jc06rj).


### Source mix audition

All-sources playback offers per-source mute and solo. Mute wins over solo; an empty mix remains silent while the clip transport advances. Dry playback bypasses the mix. Room-response WAV export uses the active mix and is unavailable for an empty mix. Mix preferences are tab-local, bounded to eight sources, and separated between current and captured reference rooms; project import and reference replacement clear the corresponding mix. The audio output gate prevents an old mix from leaking while a replacement response renders.

Focused checks: `mix-probe.mjs` exercises Chromium keyboard focus, separate reference state, all-muted export, dry mode, and tab reload (run `20261230T071348952Z-30835-ofjd16`). The app, mix, and audio Node tests pass (run `20261230T071428185Z-33735-iy7dbt`), including silent clip position, dry bypass, and repeated isolated update.

The staged Chromium playback probe `mix-playback-probe.mjs` measures the actual Web Audio output for an original right-channel test tone. It verifies sustained sound after mute/solo, all-muted silence while clip position advances, unmute restoring sound, and stereo dry bypass. Run `20261230T071900220Z-53788-8fbc1x` passed against `../acoustic.semio-tech.com`; dry channel RMS was 0 left and 0.01135 right.


### Room modes

The analytical view lists all returned rectangular-room modes below a local 50–500 Hz ceiling. Equal-height stems identify predicted frequencies without implying amplitude; the native radio table distinguishes tied mode indices and keeps keyboard selection visible while scrolling. Copy states the rigid-boundary model and separates predictions from measured peaks. Empty and truncated results are explicit.

`modes-ui-probe.mjs` passed source Chromium in English and German at 320 and 1280 pixels, covering ceiling changes, the 64-mode limit, native arrow navigation and scroll retention, room edits, and independent selection of tied frequencies (run `20261230T072220049Z-70513-foxfx6`). The app Node suite passed run `20261230T072237031Z-71993-j9pg9z`.


### Room modes CSV

The panel exports its currently displayed bounded result with a stable seven-column, UTF-8 CSV: `ceiling_hz`, `truncated`, `index_x`, `index_y`, `index_z`, `kind`, and `frequency_hz`. Ceiling and truncation are repeated on each mode row. An empty result contains one metadata-only row with empty mode fields.

`modes-csv-probe.mjs` used the independent d3-dsv parser on actual downloads from Chromium and WebKit in English and German. It covered frequency ceilings, three distinct tied modes, 64-row truncation, and empty metadata (run `20261230T073033396Z-18177-gx9wdg`). App Node tests passed (run `20261230T073033493Z-18178-2ae6w4`). A separate width-3 shrink check confirmed atomic point clamping (run `20261230T073111787Z-22126-3j1oty`).


### Normalized mode shape

The initially collapsed mode-shape section samples the selected rigid-wall mode only while open. Its height is local and can be set to the selected listener’s height. The projected listener is marked, signed positive and negative regions use solid and hatched patterns, and the keyboard/touch point inspector reports coordinates and normalized signed pressure. It does not represent dB or predicted loudness. Grid resolution follows `max(21, 2n+1)` per horizontal axis to preserve high-order modes.

`modes-shape-probe.mjs` passed source Chromium and WebKit in English and German at desktop and narrow widths, checking lazy loading, arrow focus, pointer selection, independent cosine values, height changes and the listener shortcut. It also checked adaptive sampling in a 100 m elongated room (run `20261230T073753365Z-56851-gzcgv0`). The app Node suite passed run `20261230T073753348Z-56850-oydusn`.


### Saved-heading WAV investigation

The staged full Chromium harness originally reported a large reference WAV mismatch (run `20261230T073901249Z-62755-hybnpc`). A focused sequential staged probe compared the selected A/B buttons and captured offline audio node parameters. Five baseline and eight reference exports matched exactly while the turned control differed (run `20261230T074052550Z-72863-ve5726`). Twelve independent cold contexts showed restored reference exports within one PCM unit, with panner and other node parameters matching the baseline; the turned controls differed (run `20261230T074122713Z-75668-ro27jo`). These results do not establish the original failure cause.

The full harness now asserts both A/B selection states and emits current and saved headings, restored-versus-turned PCM and offline panner parameters on a mismatch. Existing PCM tolerances are unchanged. Four sequential staged Chromium runs passed: `20261230T074210177Z-79987-475tto`, `20261230T074220989Z-80865-beo0fr`, `20261230T074228920Z-81719-nsu7ht`, and `20261230T074243582Z-82718-mpgb7m`. No application code was changed.


### Headphone octave monitor

The listening sidebar provides a tab-local broadband or 125–4000 Hz octave monitor. Its live audio branch uses a Web Audio band-pass with Q=√2 and smoothly crossfades with broadband; it does not restart the clip or affect room impulse WAV export. The control supports arrow keys and Home/End while retaining focus.

`octave-monitor-probe.mjs` analyzed an original two-tone clip through actual Web Audio output in Chromium and WebKit. Relative 250 Hz energy fell 14.66 dB when selecting 1 kHz and returned to baseline on broadband reset; clip time advanced and room/direct/dry remained playing (run `20261230T074834030Z-16480-3lxw3f`). App and audio Node tests passed run `20261230T074912268Z-20316-kuukt1`, including band validation, Q and transport continuity.


### Headphone frequency response

The optional analysis renders the full room impulse for the active current/reference audition and selected source mix. It reports one-sixth-octave left/right energy relative to unity, including a solid/dashed graph, keyboard range inspector and numeric table. It states that values are not measured SPL and exclude the headphone monitor filter. It shows progress, supports cancellation, disables an empty mix, and clears results when the auditioned pair, heading, room response, mix or origin changes. Playback mode and monitor filter do not invalidate this full-room result.

`spectrum-ui-probe.mjs` passed source Chromium and WebKit in English and German at desktop and narrow widths, covering actual worker calculation, keyboard focus/readout, monitor/mode independence, room-edit invalidation, immediate cancellation, reference selection and empty mix (run `20261230T075736208Z-72068-703swr`). The app Node suite passed run `20261230T075747990Z-73201-30estz`.


### Source directivity

The source controls expose omnidirectional/cardioid directivity and heading independently of listener orientation. A directional wedge appears in plan and 3D for cardioid sources. New sources start omnidirectional at zero heading. Coverage retains finite rear-direction levels in both the map and CSV.

`source-directivity-probe.mjs` supports Chromium, WebKit and Firefox via `ACOUSTIC_TEST_BROWSER`, and English/German via `ACOUSTIC_TEST_LOCALE`. It verifies keyboard focus, visual pointing, 40 dB front/rear direct-energy ratio, reload persistence, coverage and new-source defaults. Source runs passed Chromium `20261230T080829218Z-48411-nirlhw`, WebKit `20261230T080838384Z-49230-5zihsh`, Firefox `20261230T080909030Z-52673-lbwi69`, and German Chromium `20261230T080932497Z-55727-x4zi41`. The app Node suite passed `20261230T080803461Z-45448-xyof3c`.


### Air absorption controls

The room controls expose relative humidity and an air-absorption toggle. The copy identifies ISO 9613-1 octave centers and 101.325 kPa and explains that humidity is retained when disabled. The octave detail table shows dB/m to six decimal places, while analytics CSV carries the unrounded coefficient.

`air-absorption-probe.mjs` verifies keyboard focus, fractional humidity persistence, enabled and disabled acoustic response, the per-band table and CSV in an 80 m room. Chromium English passed `20261230T082122954Z-45615-1c6h4f`, WebKit German at narrow width passed `20261230T082130825Z-46465-hks4fi`, and Firefox English passed `20261230T082141629Z-48407-e123lr`. The app Node suite passed `20261230T082152963Z-49769-gwauay`.
