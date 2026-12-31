# Flow authored layouts

Flow's Generate mode now selects its published Generate layout. The previous mode definition had no layout ID, so the common mode resolver fell back to the Edit layout. The native definition test now checks the link and the three ordered window fractions.

The standalone check compiled the actual Flow Edit and Generate layout functions and the shared native layout builder. Both profiles matched the neutral fixture and SQLite. An earlier run failed at the missing Generate layout link. The shared opening check also passed all seven cases, including recovery from an all-zero set of saved sizes.

Chromium mounted the production React Layout, Canvas, and Mode components using those profiles. Edit, Generate, and reopened Preview filled 834 and 1,440 px with contiguous panes and exactly one compositor segment at each of 40 sampled seam positions. This checks rendered layout and shared borders with the authored pane data. Loading an actual Flow guest and executing the full native tests are still open.
