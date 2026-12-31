# CAD Hub lock drift on December 31

The managed cut `cd9e33d84e54` retains Hub lock digest `423bda9ce6a9438ed568e12ba1e7111a46937d09ced49feac711f97c4df32de5`. Live had already advanced from the earlier observed `13c345e6` prefix to `bc2f5c92ce4adabaee44ddb076476b154032a610e8012d2adb941aee3e2f29fb` by the time of this comparison. Both files contain the same 5,315 package identities. The only package row difference is that the live acoustic component declares dependencies on `semio-s-artifact-stdio-csv` and `semio-s-artifact-stdio-wav`. Its live manifest adds those exact dependencies and both paths resolve through the unchanged Hub workspace manifest. The stdio CSV and WAV manifests and lock rows are byte-for-byte and semantically preserved, respectively. Both CAD component manifests and their package rows are unchanged between the two states.

The strict run can continue using its own managed lock. The current live lock accounts for the live acoustic manifest, and there is no evidence for applying the previous CAD lock correction to live. No repository sources or lock files were modified.

Receipts `20261231T161245973Z-69462-9g1kgh`, `20261231T161256276Z-69927-e0j6d7`, and `20261231T161310588Z-70514-kyvk9b` record the read-only TOML comparisons.
