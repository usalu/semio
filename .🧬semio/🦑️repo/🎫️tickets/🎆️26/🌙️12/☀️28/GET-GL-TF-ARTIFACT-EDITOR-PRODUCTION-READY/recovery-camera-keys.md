# Camera keys during saved-picture recovery

The live 3D viewport supports Alt+Arrow for orbit and Alt+Shift+Arrow for pan. The saved-picture overlay intercepted those keys while the document reopened, although it allows ordinary camera keys and retains navigation for handover. This made the advertised alternate camera gestures unavailable during recovery.

The overlay now passes Alt with arrow keys within a pictured window. Other Alt shortcuts, Ctrl/Meta chords and editing keys remain blocked. The neutral camera-key cases compare the overlay decision to the live viewport route using actual jsdom KeyboardEvents. Two Alt-arrow cases failed before the change; all seven cases and 14 assertions passed afterward (run `20270101T053728468Z-19529-5acda6`). This is a focused event-routing test, not a mounted WebGL recovery run. No native build was started.
