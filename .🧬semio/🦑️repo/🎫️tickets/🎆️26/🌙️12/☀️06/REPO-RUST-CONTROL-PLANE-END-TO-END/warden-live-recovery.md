# Live Warden recovery

The stable host used a fresh enforcing Warden under PID 15566 with code db50720e3441181e. Its PID and original start text matched the default host capacity lock. The currently authored source digest was 21e6fd7b8e88ddd9. Run 20261217T085833830Z-97678-adu853 independently checked that tuple and normal memory pressure before recovery.

The explicit recovery command reserved 256 MB through Repo and returned replaced in 20261217T085848256Z-97894-483dzm. Its private ready and armed acknowledgments preceded the graceful release. The independent read in 20261217T085908904Z-98486-gr3t4v observed PID 98374 in the lock and state, matching digest 21e6fd7b8e88ddd9, enforce mode, normal pressure and a fresh tick. PID 15566 had exited.

A later source change triggered an automatic handover. The independent probe in 20261217T090814106Z-7975-ghl5kj found PID 2144 owning the lock and enforcing digest 02001cb88e2d9f0c under normal pressure. The previous PID 98374 had exited.

No memory pressure was generated for this verification. The live identity establishes activation of the Warden source. Synthetic warning/danger fixtures establish the new decision and process signalling behavior. Future observations are needed for measured production overrun response or incident recurrence.

[Recovery protocol and fixture proof](warden-explicit-handover-recovery.md) · [Early warning protection](warden-early-speculative-overrun.md)
