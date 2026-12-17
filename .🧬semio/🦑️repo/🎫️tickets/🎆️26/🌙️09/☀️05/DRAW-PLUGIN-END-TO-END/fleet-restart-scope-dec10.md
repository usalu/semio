# Fleet Restart Scope Check

At 13:38 UTC on December 10, the hostname was `semio-g1-m10.fritz.box`. The local fleet machine record and daemon lock both identified `g1-m10`. The lock listed PID `47197`, and a fresh process query confirmed it was running. The coordinator lists `g1-m10` as a partial upgrade that failed self-check and requires a local daemon restart. This was an identity and process check. The same daemon PID remained running after the check.

At 15:55 UTC the daemon lock still identified `g1-m10` and listed a different live PID, `70099`. The process had been running for about 51 minutes. This Draw session did not restart either process.

The fresh daemon health record still identifies code digest `e1bd80397be8…`, the previously observed old code. The latest local edit-health record remains `broken`. The process replacement did not establish the staged upgrade.

At 16:24 UTC the lock listed PID `91327`, still on `g1-m10`. The fleet health digest remained `e1bd80397be8…`. Neither process transition was initiated in this Draw session.

At 17:01 UTC the g1-m10 daemon lock recorded another live PID, 53173. This Draw session did not initiate that change. Repository tests continued locally when the fleet cache health endpoint was unavailable.

At 17:20 UTC the capacity process inventory confirmed PID 53173 had booted the old fleet code e1bd80397be8. This check did not change the daemon.

The 17:36 UTC check still found PID 53173 alive. The Draw build is running through the local native tool route.

At 18:20 UTC the recorded daemon PID 53173 was still live, and the machine identity still matched g1-m10. This check made no process change.

At 21:20 UTC the host still identified as g1-m10. The lock and current heartbeat agreed on live PID 90138 and code digest e1bd80397be8. The local replica heartbeat is fresh, and edit health remains unchecked. This check made no process change.

At 22:58 UTC, g1-m10 still had live PID 90138 and the old code digest e1bd80397be8. The daemon health record still refused automatic adoption of the staged 0d41ab9 upgrade and reported shared-source trust as blocked. No process change was made during this check.
