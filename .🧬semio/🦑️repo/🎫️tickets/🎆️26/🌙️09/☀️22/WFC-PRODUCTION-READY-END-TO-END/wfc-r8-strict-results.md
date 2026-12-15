# R8 Strict Browser Results

The authenticated R8 five-variant English/German run completed with exit 1. Grid2D passed 86/86 and Grid3D passed 88/88. Bitmap passed 82/92; the unavailable public Pin action caused dependent authored-pin checks to fail, and the input screenshot was camera-sensitive. The output action declaration now exposes Pin and a focused fixture covers its palette registration.

Graph2D passed 56/62. The English authoring observer missed a History row that the saved event log independently confirmed; its skipped solve caused dependent coverage failures. Both graph reload screenshot checks timed out waiting for element stability. Graph3D passed 89/90; its English graph reload screenshot timed out for the same observer reason. Graph and Grid summaries reported no uncaught or hard errors.

The ticket now waits for an actual readable History pane and exact authored prefix and uses a viewport crop with exact public geometry plus nonblank pixel evidence. These changes and the Pin declaration require a fresh authenticated R9 run; R8 did not execute them. The full raw run remains in generated/wfc-browser-r8-strict-all.log while the ticket is active.
