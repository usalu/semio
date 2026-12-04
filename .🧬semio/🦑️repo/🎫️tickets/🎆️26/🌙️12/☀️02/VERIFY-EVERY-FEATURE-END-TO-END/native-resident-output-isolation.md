# Native Resident Output Isolation

The full serial guest-contract run failed three resident output tests after three paired admission tests failed. Each resident test passed in a fresh process, and the same serial suite passed all 19 remaining cases when the three admission cases were skipped.

The admission tests create the process-wide UI arena and call assert_delivery_choice before the paid close_plugin_step retirement loop. A failed assertion unwinds past that loop and leaves the arena lifetime owner active, causing later tests to fail at the fixture ownership assertion. The admission clock mismatch is the primary failure under repair. Clearing the owner or bypassing paid cleanup would hide the ownership contract; validate the full serial and concurrent suite after repairing the primary admission failure.
