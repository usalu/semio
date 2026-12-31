# House staffage condition tests

The existing house appearance derives daylight from the selected civil time and the site, and resolves explicit weather against the selected daily climate. The prior weather reference expected play at 3 mm rain.

The independent JSON cases exercise all eight sites at night and morning and under moderate rain, wind-driven rain, heavy rain, shallow and deep snow, extreme heat, and explicit zero overriding adverse daily data. The adapter compares the returned activity, outfit and umbrella against the authored JSON through AJV as well as the differential oracle. Fixed daily climate isolates selected-hour temperature from annual normals.

Each authored house also has its own dry afternoon activity and an evening walk. The same 12/19/26 °C daily sample checks a mild morning outfit and summer afternoon/evening outfits. The established house-weather differential independently checks local civil offsets and daylight against SunCalc, including winter and summer dates.

Validation: both new subjects matched their authored oracles via the registered Bun runner. Existing house-weather, house-daily-rain and house-weather-calendar subjects also matched their oracles. Repository test-file and typecheck operations were queued by machine capacity.

The DST scenario compares 32 local noons immediately before and after the spring and autumn transitions to an independent Intl time-zone scan; it passed. All three new adapter scenarios passed. The queued repo test-file and typecheck operations were cancelled after prolonged capacity waits.
