# History patch acceptance

The ShellHost history callback now returns false for a missing patch or owner and returns the actual acceptance after the synchronous history store update. The signed actor publication can therefore distinguish an applied patch from a refused one. Existing callers that do not use the return value keep their behavior.

A neutral fixture executes the actual callback against the real synchronous history store and projection functions, with a SQLite acceptance oracle. It failed before the change with an undefined return (`20261226T235839201Z-86450-ruqsze`). The fixture and existing host-effects suite passed 6 tests, 32 assertions (`20261226T235856450Z-88496-cwspe7`). No heavy build was run.
