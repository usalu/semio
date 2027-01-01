# 💽️ The disks while the healers pause (1 January 2027, 10:28)

Free disk in GiB. Course from each Mac's own measurements (`disk-course.ts`); where the agent is gone, from my half-hourly log. "Healer clearing" = last `collect-disk` that ended well / that failed.

| Mac | 06:30 | 07:30 | 08:30 | 09:30 | 10:28 | per hour | lowest | Healer clearing | Pause | Agent |
|---|---|---|---|---|---|---|---|---|---|---|
| **g1-m22** | 17.8 | 19.5 | 17.0 | 13.1 | **7.5** | −2.7, **since 10:09 about −17** | now | 1 Jan 02:51 / 01:49 | yes | no |
| **g1-m02** | 4.7 | 4.0 | 4.4 | 4.4 | **3.2** | about level, swings | 2.1 | 27 Dec / 1 Jan 03:03 | yes | no |
| g1-m20 | 3.7 | 4.4 | 3.0 | 6.9 | 4.6 | swings | 2.3 | 27 Dec / 31 Dec | yes | yes |
| g1-m03 | 3.6 | 2.8 | 4.4 | 7.9 | 6.1 | swings | 1.0 | 23 Dec / 31 Dec | yes | yes |
| g1-m06 | 13.7 | 11.6 | 10.7 | 9.0 | 7.4 | −0.8, since 06:30 about −1.6 | 6.8 | 27 Dec / 31 Dec | yes | no |
| **g1-m08** | 38.2 | 34.8 | 31.3 | 25.6 | 20.9 | **−4.5** | now | 31 Dec 22:15 / 30 Dec | yes | no |
| g1-m12 | – | 10.9 | 7.9 | 8.0 | 7.8 | −0.9 | 7.3 | 31 Dec 17:04 / 1 Jan 03:23 | yes | no |
| g1-m11 | 18.0 | 13.7 | 14.0 | 12.9 | 12.8 | level | 12.0 | 31 Dec / 31 Dec | yes | no |
| g1-m17 | 20.5 | 17.9 | 19.6 | 18.8 | 17.8 | level | 16.5 | 30 Dec / 30 Dec | yes | yes |
| g1-m16 | 7.5 | 7.3 | 7.5 | 7.6 | 7.6 | level | 5.4 | 29 Dec / 31 Dec | yes | yes |
| g1-m07 | 4.7 | 4.9 | 10.7 | 11.6 | 11.1 | rises | 3.6 | 29 Dec / 1 Jan 02:38 | yes | yes |
| g1-m01 | – | – | – | – | 9.1 | not known | – | 24 Dec / 1 Jan 03:22 | yes | yes |
| g1-m15 | 14.9 | 14.7 | 14.5 | 14.4 | 13.2 | level | 11.5 | 31 Dec / 31 Dec | yes | yes |
| g1-m10 | 16.8 | 17.1 | 14.1 | 18.3 | 16.2 | level | 13.9 | 1 Jan 00:35 / 02:37 | yes | yes |
| g1-m18 | 12.4 | 13.8 | 13.7 | 16.2 | 16.3 | rises | 11.0 | 31 Dec 06:06 / 1 Jan 02:55 | yes | yes |
| g1-m14 | 39.4 | 40.1 | 40.1 | 40.2 | 40.0 | level | 39.1 | 25 Dec | no | yes |
| g1-m21 | 134.5 | 133.1 | 133.1 | 134.1 | 128.4 | −0.5 | 127.3 | never | yes | yes |

## Who clears, without the healers
- **The cured clearing runs nowhere by itself.** `repository-partitions` is an explicit class: only a request that names it starts it. Since 08:48 nobody has asked for a real run.
- The agent's own routine (`worktree-cache`, `build-outputs`, `cache-images`) runs where an agent lives and frees between 0 and 0.3 GiB each time.
- The healers' `collect-disk` has been held since 03:29 on 21 Macs. Before that it seldom helped either: only on g1-m10 and g1-m22 did one end well on 1 January; on g1-m21 none ever did, on the other 14 the last was in December.
- On Macs without an agent (m02, m06, m08, m11, m12, m22) nothing clears at all.

## What the cured clearing would free (dry runs by the Macs themselves)
g1-m16 26.3 GiB (09:03: rust 24.3, products 2.0), g1-m07 4.1 (07:17), g1-m02 11.0 (05:28, old version), g1-m20 2.9 (05:38, old version).

## A finer pause: not possible
The healers keep ONE lease per Mac and take it before every action, whatever it is. The pause holds that lease; it cannot let one action through. And `collect-disk` is not what we want: the verb behind it clears the Rust store whole below 24 GiB and ends running builds below 4 GiB. Installed mesh programs do not have mesh 42.
