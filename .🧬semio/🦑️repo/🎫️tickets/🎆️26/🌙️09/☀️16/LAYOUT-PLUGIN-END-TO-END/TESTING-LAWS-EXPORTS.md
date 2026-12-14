# Testing Laws Export Compile Fix

The testing-laws facade exported two absent reactor maintenance metrics and an absent paged document fixture. None has a definition in the plugin subtree or a use in the Draw and OS module trees. The three dangling exports were removed; existing tests, fixtures, and measured load helpers remain unchanged. The central build owns verification.
