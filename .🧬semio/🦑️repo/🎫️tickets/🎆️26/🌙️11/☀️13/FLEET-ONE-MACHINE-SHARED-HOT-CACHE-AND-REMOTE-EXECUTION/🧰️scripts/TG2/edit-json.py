from lib import edit
edit("📖️texts/🟦️.ts",[("a gate whose scope exceeds the crate cap says it is too large and must be split (`too-large`), every other","a gate whose scope exceeds the crate cap says it is too large and must be split (`too-large`), a gate whose live baseline did not complete says that no red is proven to be the stage's and that the landing is to be retried (`baseline`), every other")])
edit("📖️texts/🔣️.json",[
('    "gate.not-run-capacity": {','''    "gate.not-verified-baseline": {
      "en": "{gate}: NOT VERIFIED ({seconds} s), the baseline of the live tree did not complete, so no red is proven to be caused by this stage; retry later without restaging: {running}",
      "de": "{gate}: NICHT GEPRÜFT ({seconds} s), die Referenzmessung des Live-Baums wurde nicht abgeschlossen, daher ist keine Rötung als von dieser Stage verursacht belegt; später ohne neues Stagen erneut versuchen: {running}"
    },
    "gate.not-run-capacity": {'''),
])
edit("🧬️schema/🔣️.json",[
('"reason": {"description": "Why an unverified gate is unverified when it is not its host budget: its test files waited past the capacity bound and did not run (retry later), or its Rust scope exceeds the crate cap (too-large: split the stage).", "enum": ["capacity", "too-large"]},',
 '"reason": {"description": "Why an unverified gate is unverified when it is not its host budget: its test files waited past the capacity bound and did not run (retry later), its Rust scope exceeds the crate cap (too-large: split the stage), or the baseline of the live tree for its reds did not complete (baseline: no red is proven to be the stage\'s, retry later without restaging).", "enum": ["capacity", "too-large", "baseline"]},'),
])
