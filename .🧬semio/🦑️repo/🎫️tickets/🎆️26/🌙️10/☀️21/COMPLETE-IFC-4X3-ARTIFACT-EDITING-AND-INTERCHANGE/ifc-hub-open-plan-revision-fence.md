# Hub open-plan checkpoint consistency

The authenticated open-plan handler now samples the directory revision before reading the descriptor and active checkpoint. The existing recheck compares the same revision after target validation and before issuing the plan. The four moved lines preserve the existing bounds, authorization recheck and catalog retention. [Changed handler](../../../../../../../🌎️hub/🏗️bootstrap/🔑️access-grants/🦀️.rs)

The production source regression failed before the change in `20270101T105717478Z-37799-0mo6g7`. After the change, the source regression and the existing SQLite and bounded projection tests passed seven cases and 26 assertions in `20270101T105749153Z-42519-5zh2e4`. Read-only diff verification showed only the one move in `20270101T105807795Z-45304-k2cnge`. The SQLite model independently checks the event-head and active projection relationship. [Prior backend review](native-fresh-selection-owner-review.md)

Mounted two-actor acceptance still needs the actual compiled component heads, matching descriptors and authenticated actor and checkpoint bindings. This source change neither adds the separate read-only selection route nor produces a mounted receipt. [Mounted route](native-mounted-route-current.md)
