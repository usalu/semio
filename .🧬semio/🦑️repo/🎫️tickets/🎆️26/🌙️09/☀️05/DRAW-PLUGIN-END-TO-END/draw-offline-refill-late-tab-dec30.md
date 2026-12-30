# Draw offline refill visibility for a new tab

A tab that opened after the worker announced offline preparation could join a stalled refill without seeing any progress or Cancel control. The worker now remembers the latest published state of the active refill and sends it directly to the joining tab within its application scope. It does not start a second refill or rebroadcast the old state to tabs already observing it. Terminal states and cancellation retire the saved in-flight notice.

The deferred-worker fixture holds network responses before the first byte. Both normal and immediate-resume cases reproduced the missing notice in the arriving tab. They now verify one targeted notice, no additional broadcast, no notice outside the application scope, and preservation of the live foreground transfer on cancel. All 124 launcher and worker tests passed in run 20261230T025013681Z-63369-by16xa. The controlled Vite release staged and promoted to an isolated destination, with installed bytes verified in run 20261230T025013687Z-63377-rojp5j.

The two previously pending keyboard context-loss cases passed under one admitted worker. They cover simultaneous physical and keyboard input deduplication and wiring from the real canvas host. This is mounted renderer evidence; production browser and hardware context-loss coverage remain separate.
