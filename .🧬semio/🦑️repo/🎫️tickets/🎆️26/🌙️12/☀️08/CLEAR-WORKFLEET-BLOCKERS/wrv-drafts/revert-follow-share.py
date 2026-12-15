#!/usr/bin/env python3
"""Draft (closure, apply only after LANDED): follow gets a time share proportional to the backlog. Pace gains catchUpQueue and catchUpFollowSliceMilliseconds; follow_slice takes its slice from follow_slice_milliseconds(queued); a unit test pins the table. Idempotent: python3 -I apply-follow-share.py [--dry]."""
import sys
R="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/"
dry="--dry" in sys.argv
def edit(path,pairs):
    s=open(R+path,encoding="utf8").read();changed=False
    for old,new in pairs:
        if old in s and new not in s: continue
        assert s.count(new)==1,(path,new[:60])
        s=s.replace(new,old);changed=True
    if changed and not dry: open(R+path,"w",encoding="utf8").write(s)
    print(path,"reverted" if changed else "already reverted",("(dry)" if dry else ""))
edit("🧬️schema/🔣️.json",[('    "followSliceMilliseconds": 500,\n','    "followSliceMilliseconds": 500,\n    "catchUpQueue": 2000,\n    "catchUpFollowSliceMilliseconds": 4000,\n')])
edit("🦀️.rs",[
('fn follow_slice(replica: &mut Replica,','/// 🛬️ The slice of one follow turn: `followSliceMilliseconds`, and `catchUpFollowSliceMilliseconds` once at least `catchUpQueue` paths wait, so a replica far behind the fleet spends most of its turn applying (the other duties keep their own duty bounds).\npub(crate) fn follow_slice_milliseconds(queued: usize) -> u64 { if queued as u64 >= pace("catchUpQueue") { pace("catchUpFollowSliceMilliseconds") } else { pace("followSliceMilliseconds") } }\n\nfn follow_slice(replica: &mut Replica,'),
('slice: Some(Duration::from_millis(pace("followSliceMilliseconds"))), stop: cancelled','slice: Some(Duration::from_millis(follow_slice_milliseconds(queued))), stop: cancelled'),
('sliced.elapsed() >= Duration::from_millis(pace("followSliceMilliseconds")) || cancelled()','sliced.elapsed() >= Duration::from_millis(follow_slice_milliseconds(queued)) || cancelled()'),
])
edit("🧪️tests/🦀️.rs",[('#[test]\nfn an_unreachable_store_keeps_the_last_retirement_view()','#[test]\nfn the_follow_slice_grows_with_the_backlog_and_returns_when_it_is_small() {\n    use super::follow_slice_milliseconds;\n    for (queued, expected) in [(0usize, 500u64), (1999, 500), (2000, 4000), (323_000, 4000)] { assert_eq!(follow_slice_milliseconds(queued), expected, "queued {queued}"); }\n}\n\n#[test]\nfn an_unreachable_store_keeps_the_last_retirement_view()')])
