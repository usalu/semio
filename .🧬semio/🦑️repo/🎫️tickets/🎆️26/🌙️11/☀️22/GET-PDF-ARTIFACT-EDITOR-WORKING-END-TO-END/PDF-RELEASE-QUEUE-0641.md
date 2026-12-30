# PDF release submission after preflight wait

At 06:41 UTC I stopped the owned rel42 launcher before it submitted. It had waited roughly 51 minutes for immediate headroom and created no compile capture or site. Its exact build run `20261228T054952000Z-63755-rnrdp2` returned 130 and the paired validation watcher reported that terminal exit. No other user process was stopped.

Rel43 uses the existing lean profile with its cap of 1,792 MiB and the standard reachable-capacity preflight. It has no additional immediate-headroom threshold. The normal repo capacity queue now determines admission and keeps all host floors and warden decisions in place. The build request is `20261228T064136726Z-68361-6pv5y9`; the watcher for exactly that launcher and site is `20261228T064136726Z-68360-jzkptp`. The pre-compile owner graph snapshot exists. The first ledger line was a 512 MiB command-stage wait, which is not the final requested release grant or evidence of compile admission.

By 06:45 the bootstrap had progressed to the scheduler's actual 1,792 MiB request, which was waiting in its normal queue. The earlier unqueued launcher and its watcher remain stopped.

The independently queued native page-editor check still has no compile phase. No fresh PDF component, site seal or Pages handoff has been produced. The deployed proof of concept remains accompanied by its earlier verified evidence.
