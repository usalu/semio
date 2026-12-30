# Graph test termination correlation

Capacity receipt `20261227T003919654Z-64583-1c35ce` reports the matching Cargo PID suspended at 1798331840373 during 148.02 MB/s swap-out; test receipt `20261226T235331828Z-12364-lf7cvp` ended 143 at 1798331847731, 7.36 seconds later. This establishes host-pressure correlation. The warden memory-safety source models Suspend and Cancel as distinct actions; a danger tick may cancel, but a suspension alone does not establish a later cancellation or identify the signal sender. A matching cancellation/termination receipt would be needed for attribution.
