# Byte-level browser archive admission scan

The old admission check converted every archive byte into a JavaScript string
while it looked for the ASCII history operation identity. Its default infinite
per-edit byte policy also walked the history frames without a possible refusal.
The new code scans exact wire ordinals in the input byte view and only runs the
history-frame limit when a finite per-edit threshold was supplied.

Nine neutral ordinal cases matched Python's independent byte pattern. The new
DOM-independent storage test rejected 4,194,304 text conversions before the fix
and passed with zero afterwards. Eight reader and storage-limit tests passed,
including the existing finite per-edit limit.

The retained canonical reconstruction is 8,764,628 bytes. Ten Bun measurements
after three warmups gave medians of 76.50 ms before and 0.758 ms after, both
accepting the archive. This is the host function, not an end-to-end browser benchmark.
