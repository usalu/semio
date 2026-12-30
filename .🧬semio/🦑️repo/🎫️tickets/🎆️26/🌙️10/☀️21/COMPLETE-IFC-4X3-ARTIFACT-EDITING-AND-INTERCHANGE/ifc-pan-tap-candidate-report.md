# Pan-mode stationary selection candidate

Ticket-only ifc-pan-tap-overlay.ts transforms only viewport-input.ts; ordinary source is unchanged. Frozen preimage cac0490e34f58dcd581f312087d3a1e76a08bf2697ffafe86b9c64847ebb186a → postimage c2a1c8eb355f4887b1c71b9dad779c584fc488508dddb680cb416ea6e375aa63, 5933 bytes, receipt 20261229T134502679Z-57695-6bbwar. An earlier intermediate postimage is superseded.

The candidate tracks whether the original pointer gesture is eligible to select: an isolated touch or plain primary mouse may pick on release within the existing four-pixel tolerance, even in persistent Pan. Shift at down or release, middle button, recognized drag, pinch continuation and cancellation cannot pick. Ctrl/Alt/Meta mouse in Pan is excluded as non-plain; prior non-Pan Ctrl behavior remains. It does not alter the downstream selection/draft guard, camera pan, mode or fit.

Schema-validated neutral gesture suite ran actual viewport handler with a fake canvas. Baseline 20261229T134300009Z-49858-v1d8fj failed only Pan mouse/touch taps. Candidate 20261229T134456409Z-57303-qsvs7k passed 18 tests / 23 assertions, including shift, middle, modifiers, Pan persistence, threshold/release-only movement, drag, cancellation and pinch. This is a simulated pointer test, not a real browser/touch-device or accessibility run. No Chromium, ordinary source or suite manifest was changed.
