# Duplicate animation labels

Source audit, 2026-12-30; no browser test or product mutation. A loaded glTF can have two distinct animation clips with the same authored name. The mounted world rig transport renders each option with its distinct `item.id` but the visible and accessible text is just `item.name` (`🌐️World3dHost/🎞️rig/🎛️transport-bar/🟦️.tsx:45–56,70–71`). Both choices therefore have the same name even if they play different motions. Disabled clip faults use the same ambiguous label at line 97. The adjacent camera menu already counts duplicate names and adds the source node ordinal. `WorldRig` mounts the transport when the lane contains clips (`🎞️rig/🟦️.tsx`); the scene host is registered as `world-3d` in `🪢️ElementHosts/🟦️.ts:47`.

A narrow fix is to count clip names and add a localized ordinal to duplicates, including fault messages, while leaving their ID values intact. Cover an actual mounted transport with two same-name playable clips and one disabled same-name clip; assert distinct accessible names, correct selection identity and diagnostic attribution in English and German. Existing transport reducer tests cover clip identity and timing (`🎞️rig/🧪️tests/⏯️transport/🟦️.test.ts`); they do not establish option labels. No tests were run in this audit.

## Implementation and verification

The animation picker now gives repeated names distinct ordinal labels and uses the same label in disabled-clip notices. Authored names that resemble generated labels remain distinguishable. Clip selection keeps the existing animation ID and duration.

The mounted English and German fixture confirmed that all five options were individually reachable by accessible name, the disabled option and its localized notice matched, and selecting a repeated name targeted the intended animation. All 17 timeline and transport-bar tests passed. The separate 16-case transport reducer suite passed, including the Three.js playback oracle.
