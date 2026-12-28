# Block 3D original-file picker feedback

The mounted Block 3D picker uses the shell's original-file transfer. The browser now classifies an empty file, an over-limit selection, and a file that changes while being read through typed results. The shell reports them in English or German. Other file-transfer failures use the file-specific import notice. The browser suppresses late notices after the original document has retired.

The transfer reports acknowledged bytes while it sends file pages. Once it asks the editor for the final receipt, it switches the running task to indeterminate progress and keeps the existing cancellation signal until settlement. The sender retires the original request once on each refusal or cancellation.

The shared fixture covers empty, oversized, changed, accepted, refused and cancelled files. The Chromium case uses browser File objects and the actual picker code with a controlled editor receipt. It checks refusal before opening a file transfer, and abort during final settlement after one intact page. All seven passed under `20261228T071051825Z-35419-ece54v`. The two shared host-outcome and original text cancellation suites passed 12 tests under `20261228T071132285Z-37433-8vtd8a`.

The next Pages browser gate selects empty and oversized SBRP files after an exact BRep roundtrip. It checks the visible messages and the unchanged World mesh and instance lists. That mounted check is pending a rebuilt release.
