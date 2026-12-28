# React reload and directory worker cleanup

An admitted plugin retirement can complete before the directory bootstrap worker refuses its close message. The production reload hook previously reported failure and disposed the prepared replacement in that case, after retirement had already removed the predecessor's program owners. The direct React regression reproduced this as a failed reload.

The reload now reports the cleanup error and publishes the prepared candidate. The directory owner always clears its local abort, listener, pending receipt and owned instance when closing, including when its worker rejects the close message. The shared close promise clears its retirement bookkeeping on either outcome without creating a second rejected promise.

The retained direct test calls the actual React hooks in JSDOM and the actual directory close function. It reproduced the reload failure before the fix and passed afterward. It also checked that a failed worker post releases local state exactly once, dependency reservations still hold, and a rejected uninstaller still releases its bookkeeping. The separate group hook proof and source limits on all three updated files passed. These checks use a synthetic rejected worker call and do not establish end-to-end rendering or worker recovery.

- [Direct hook and close proof](react-uninstall-disposal-proof.ts)
- [Group retirement proof](react-group-retirement-proof.ts)
