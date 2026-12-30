# 💤️ idle-grant 8/1: the test is wrong

a. The status report test picked its grants by position (`fixture.cases[0]`, `[1]`, `[2]`). Four adopted-run cases were later put at the top of the corpus, so it judged another grant: an unadmitted run idle for 30 s, charged 180. The product answer is right.
b. It now picks them by name. The expected 540 stays: the report names what admission commits, and for this retained grant the settled charge (284 + 256 = 540) is below the idle charge (2 × 284 = 568, the corpus figure).

## State

**Not run** (waiting for TESTS OK).

## Apply

    sh apply.sh --apply
