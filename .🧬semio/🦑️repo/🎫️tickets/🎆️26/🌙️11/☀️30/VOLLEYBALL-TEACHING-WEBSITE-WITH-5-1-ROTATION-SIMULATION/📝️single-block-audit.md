# Single Block Demonstration Audit

The single read and single swing block demonstrations use the same clip, spot, feed, launch and timing. The catalog describes different timing: read jumps after attacker takeoff; swing jumps on set release. The technique demo selects a special composition only for double blocks; the single blocks both follow the family block branch. It schedules the same clip on the same beat without showing a setter or attacker, and does not use catalog timing metadata. Thus their defining distinction is not visible.

Evidence: 🎓️teaching/🏐️volleyball/🗂️catalog/🎯️techniques/🔣️.json (block-single-read and block-single-swing); 🎓️teaching/🏐️volleyball/🌐️site/🎯️targets/⚛️react/🔨️modules/🔌️library/🎯️technique-demo/🟦️.ts lines 20–40 and 64–67, 110–119.

The setup zone selection influences movement: setup maps a picked zone to a rotation; StartMatch receives that rotation and the rally planner derives formation from the state rotation. Evidence: simulator setup lines 52 and 62, match lines 50 and 87, rally planner line 49.
