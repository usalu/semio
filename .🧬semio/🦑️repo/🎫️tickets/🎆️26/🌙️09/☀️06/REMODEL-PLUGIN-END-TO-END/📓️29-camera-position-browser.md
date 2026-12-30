# 🎯️ Camera position browser journey

The `camera-position-prior` step in `📜️ship-qa.mjs` reconstructs the sample, chooses two recovered photos in the real gallery, edits the first camera’s X coordinate, switches selection twice, checks the edited value remains, and uses the keyboard Undo action to verify the initial value returns. It uses real input events and application UI, never calls a plugin command directly. When run alongside `3d-shot-visibility`, it reuses that step’s completed reconstruction.

Run against candidate 2 after its compile and other browser work are finished:

```
repo tools exec node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/📜️ship-qa.mjs http://127.0.0.1:51818 .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/camera-position --only=3d-shot-visibility,camera-position-prior
```

The script passes `node --check`. The browser journey has not been run; UI locators and timing must be checked against candidate 2. A pass verifies dispatch, selection persistence and Undo; it does not prove that the next reconstruction uses multiple position constraints.
