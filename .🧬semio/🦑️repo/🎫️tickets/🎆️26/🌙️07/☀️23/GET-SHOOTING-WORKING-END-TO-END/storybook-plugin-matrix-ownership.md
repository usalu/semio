# Storybook plugin matrix ownership

Moved the plugin matrix browser suite into Specific's story tests and switched its catalog import to the Specific public package. The composed browser suite and neutral discovery fixture now name that owner; the test bodies and story IDs remain unchanged.

Playwright discovery initially failed on the absent Framework generated registry. After the move, the serverless list completed with 149 tests in 13 files (`20261226T185717711Z-97884-7md0p7`). The Playwright JSON report independently matched all 13 fixture paths, exceeded its 144-test minimum and contained no errors (`20261226T185753794Z-99271-zvr4tw`). No browser server or release was started.
