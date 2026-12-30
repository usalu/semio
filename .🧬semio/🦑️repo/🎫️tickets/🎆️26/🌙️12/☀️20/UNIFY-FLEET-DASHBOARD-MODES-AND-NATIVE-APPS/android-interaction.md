# Android Machine And Chart Interaction

The machine list supports case-insensitive search by ID, operating system, and displayed status. The All, Controllable, and Discovered filters combine with the search. Background fleet refresh updates the visible results while the user is editing. Machine rows and filter controls share their panel borders.

Charts select the nearest measured timestamp on tap or horizontal scrub. A marker and a timestamp with seconds identify the inspected sample. Previous and Next point buttons support assistive navigation and step only through measurements. Null readings break the trace. An explicit selection survives refresh while the uninspected chart follows the latest measured point.

The language-independent scenarios in `android-interaction.feature` cover the search, filters, and chart behavior. The host has no configured Java runtime or retained Android SDK. The repository test command was attempted, and native compilation and device interaction remain unverified.
