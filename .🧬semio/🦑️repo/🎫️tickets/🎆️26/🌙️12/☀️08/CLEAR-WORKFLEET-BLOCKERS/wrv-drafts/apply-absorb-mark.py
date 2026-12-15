#!/usr/bin/env python3
"""Draft (closure, apply only after LANDED, agreed with ATM who owns the absorb bound): a finished absorb pass is sealed with the generation of its inputs (events folded, loose objects held) and is not started again while nothing arrived, whatever 5 s passed; a changed generation resweeps after ABSORB_RESWEEP_MILLISECONDS as before. The gate also runs before the witness stems are listed and the local packs are read, so a turn with nothing new costs no disk probe. Idempotent: python3 -I apply-absorb-mark.py [--dry]."""
import sys
P="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🌿️stage/🦀️.rs"
dry="--dry" in sys.argv
s=open(P,encoding="utf8").read()
pairs=[
("const ABSORB_RESWEEP_MILLISECONDS: u64 = 5_000;\n","const ABSORB_RESWEEP_MILLISECONDS: u64 = 5_000;\n\n/// 🧺️ A finished absorb pass whose inputs did not change (no event folded, no loose object more or less) is started again after this long only, as a safety net.\nconst ABSORB_UNCHANGED_RESWEEP_MILLISECONDS: u64 = 300_000;\n"),
("        let now = wall(&self.settings);\n        self.loose_witness_at(now);\n        let (local, worktree) = (self.local_witness_stems(), self.settings.worktree.clone());\n        self.loose.local.load(&worktree, &local);\n        if self.loose.absorb_cursor.is_none() {\n            if let Some((_, at)) = self.loose.absorb_sealed { if now.saturating_sub(at) < ABSORB_RESWEEP_MILLISECONDS { return 0; } }\n        }\n",
 "        let now = wall(&self.settings);\n        if self.loose.absorb_cursor.is_none() {\n            if let Some(((generation, _), at)) = self.loose.absorb_sealed {\n                let waited = now.saturating_sub(at);\n                let unchanged = generation == self.stats.folded_events as usize;\n                if waited < ABSORB_RESWEEP_MILLISECONDS || (unchanged && waited < ABSORB_UNCHANGED_RESWEEP_MILLISECONDS) { return 0; }\n            }\n        }\n        self.loose_witness_at(now);\n        let (local, worktree) = (self.local_witness_stems(), self.settings.worktree.clone());\n        self.loose.local.load(&worktree, &local);\n"),
("self.loose.absorb_sealed = Some(((self.queue.len(), self.loose.witness.objects() + self.loose.local.objects()), now));","self.loose.absorb_sealed = Some(((self.stats.folded_events as usize, self.loose.witness.objects() + self.loose.local.objects()), now));"),
]
changed=False
for old,new in pairs:
    if new in s: continue
    assert s.count(old)==1,old[:70]
    s=s.replace(old,new);changed=True
if changed and not dry: open(P,"w",encoding="utf8").write(s)
print("changed" if changed else "already applied","(dry)" if dry else "")
