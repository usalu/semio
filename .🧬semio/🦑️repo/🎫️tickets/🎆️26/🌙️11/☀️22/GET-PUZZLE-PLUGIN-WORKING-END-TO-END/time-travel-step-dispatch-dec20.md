# Puzzle browser acceptance step dispatch

The Puzzle 2D scenario owns step 24 for persistence. The runner previously appended a second step 24 for the shared journey, then resolved both occurrences to the authored persistence handler. A normal run therefore repeated persistence and skipped the shared journey.

The runner now creates a schedule with an explicit kind for each entry. Authored IDs retain their meaning. When a shared entry conflicts with an authored ID, its ID moves above the greatest authored step. Puzzle 2D schedules persistence at step 24, the shared journey at step 26 and the console digest at step 9. Puzzle 3D, Puzzle 5D and the universal scenario retain shared steps 24 and 9. The runner and report use the same schedule.

The regression fixture failed in two cases under the previous planning logic. The canonical Dev time-travel suite passed all 59 tests across three files with the fix. A focused TypeScript check of the outcome test and its imported scheduling module passed. These checks cover planning and dispatch identities. The installed browser journeys still require a current managed Puzzle component.
