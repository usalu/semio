# Kept file opening outcome

The production kept-document entry reported success after a busy transfer or rejected replacement. Linked kept-file requests similarly returned focus and dispatched their follow-up after the open was refused.

The kept-file path now returns whether the requested document was shown or, for a background load, attached. Failure and cancellation return false. The shell replay entry forwards that result and a linked follow-up stops if its local open was refused. New-document recovery also uses the actual result. The Local Files component continues awaiting the open to control its busy state.

The production scope test reproduced two false successes in `20261228T153525799Z-86060-i31ph1`. The neutral linked-open fixture and SQLite oracle independently reproduced the stray focus and dispatch in `20261228T153509369Z-85578-9a54w0`. The final actual-scope runs passed 3/3 in live `20261228T153605395Z-87027-fmwo2g` and the private successor source `20261228T153633473Z-88304-jimtkz`. The linked-open runs passed 17/17 in live `20261228T153605395Z-87029-aqhp8k` and the private successor source `20261228T153633492Z-88303-qmjzdp`.

The live route preserves its browser-document fallback when the catalog contains no kept match. The older private standalone source has no such fallback and continues refusing an unknown ID. Both source trees separately exercise the busy, declined and out-of-catalog outcomes. These checks use the real scope with controlled ports, without a packed browser rerun.
