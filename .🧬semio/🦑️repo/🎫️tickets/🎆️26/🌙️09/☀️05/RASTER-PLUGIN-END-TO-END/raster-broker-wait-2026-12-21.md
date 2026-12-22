# Raster broker wait

At 03:17 the 0256 log showed `semio_plugin_actor_input_decoder` waiting 127 s behind active memory grants, while total completed units increased from 733 to 747. This is a queue observation, not a reported terminal failure; 120 s must not be inferred as a universal hard deadline from elapsed queue time. The admission policy retries a typed tempfail only when the failed operation settles and no other compiler failure is present; finished units are retained, and real failures or cancellation stop retry. No evidence justifies changing concurrency or bypassing the warden. No signal, edit or build was issued.


At 03:22 the managed report for generation `wmTPdVs` identified one admission tempfail for `semio_plugin_actor_input_decoder` and zero failed compiler units. The broker cancelled the held Cargo unit after a measured 127-second wait, so Cargo released its unit locks. The same canonical command began warm generation `w9W0M5u` using the completed outputs. Evidence `20261221T032211921Z-6792-2fkgqu` and `20261221T032226306Z-7330-rhmfk1`.


At 03:31 I rechecked fleet admission with the canonical scheduler client, using a 2,750 MiB request comparable to the current heavy units. It returned zero compatible idle slots and zero candidates. I kept the working local build. Evidence `20261221T033118676Z-25640-dwn7i1`.
