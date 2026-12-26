# Annual holiday selector

The live mutation schema declares `newHolidayDailyScheduleId` as an optional integer reference to `dailySchedule`. The catalogue discovers that setter for `holiday_daily_schedule_id`, and the inspector obtains its options from daily schedule targets, prepending the empty None option. The selected schedule target has an `s` prefix; `parse_reference` removes it and `set` emits the numeric value under `newHolidayDailyScheduleId`. The native facet receives an `Option<ScheduleId>` and validates it against the daily roster.

The observed failure occurred in a frozen component; this source trace does not establish whether the component contained the current schema or whether dispatch, native publication, or the acceptance interaction failed. A catalogue regression now selects an offered option and clears it, checking the resulting model through `serde_json`; the native fixture now exercises the reported absent-to-present transition and its inverse. Neither proves the live UI interaction until the rebuilt component and focused browser sequence pass.

Repository test-file was requested for the catalogue regression but was cancelled after it remained pending for several minutes without a result. Both the catalogue and native fixture need their owning tests run when capacity permits.
