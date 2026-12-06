# 🧭 Restage Brief (12/06 02:50)

Precheck at 02:50 (`T/🗑️generated/precheck-1206-0250.txt`) lists 65 of 206 queued stages as conflicting or stale with live. Method, rules and deliverables: exactly `W/brief-restage-2030.md` (and the briefs it names), plus `W/brief-wave-1206.md`. Stage root for new ids: `/Users/ueli/semio-wave-sp/1206/<LANE>/`.
The train runner (`T/🧰️scripts/H403/runq2.sh`) is LIVE again since 02:46: never touch a stage named in an unfinished START line of `T/🗑️generated/H403/train.log`.
Queue writes: one atomic write per group, re-read queue.txt/solo.txt/train.log right before, tmp + os.replace; the runner rewrites queue.txt too, so keep the window between read and replace under a second.
Also remove a `HOLD-<lane>` marker you own once the stage is green; a HOLD whose owner lane is dead (no line in coordination.md since 12/05 20:00) is yours if the stage is in your group.

Owners:
- **RS73 (capacity group):** H461i, L5c, G1n, H447h, H478g, A1l, MM1a5, MM1b6, MM1d3, MM1e8, MM1c-a8, MM1g-a7, HR2b2h, HR2b4d, JH2a7, JH2b8, N2f, H445A0p, H445Bd.
- **RS74 (admission/component group):** A2f, J1c, J2d, MM2a2, MM2b2, MM2c3, MM1c-b6, MM1g-b5, RR4d, RR2, CL2b, MM1h1d, RT1g, H469c.
- **RS75 (gates/land/store group):** GVF1b, FS2d, SP1a, LB1d, BS1c, IN1c, GT1c, GI1j, H448a11, WM1, FX12a, SC1b, WD1c, FQ1a, HR1c.
- **RS76 (caching/cli group):** FX21, CL4a2, CL4b, CL4c, RM1j, LT2c, FX9c, N3g, SA1i, F3b1, F3b4, F3b7.
- **Not yours:** JH1d/SI1g (lane JH1e), anything FI2/AW1/CM2/TR1/CW1 own this wave.
