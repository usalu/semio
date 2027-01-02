# Import-to-visible timing evidence

The existing Energy browser import scenario now measures IDF, gbXML and native Energy JSON from the open action to the first visible authored names. It records a measure only after an accepted import and a name that was absent before the action. The existing gbXML notice assertion runs alongside model observation, so its polling does not delay the timing endpoint. The strict acceptance timing contract requires these three finite millisecond observations alongside the previous twelve.

The neutral timing contract passed its independent Ajv and SQLite checks in `20270101T062228789Z-24012-tstzwg`. The updated import scenario and its imports loaded in `20270101T062243591Z-25703-fd6kww`. The browser candidate has yet to produce these measurements. The contract still specifies no absolute latency targets. Large EnergyPlus parser progress and cancellation measurements remain separate work that needs the native parser frontier.
