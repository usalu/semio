# Native .NET Unit Action

`repo units exec` uses the native action owner for standalone .NET units. The action verifies the existing unit schema and the authored SDK command shape, captures the project, admitted configuration and source bytes, then stages them under their original relative names. The registered .NET compiler gate checks the expected SDK version with the project's pinned `global.json`. The workspace receives the same implementation and reference assembly receipts. A test action records the existing success or failure verdict digest. Project references and explicit graph imports still use the existing graph-aware owner.

The public comparison found that ordinary and in-checkout scratch paths yielded different assemblies for the same key. Moving only the Rust scratch outside the checkout reproduced the exact public native digests. Both the retained implementation and reference DLL embedded `1.0.0+ee3a328d0bc5560752ef483d92e678b37c1338c7`, which is the checkout's Git revision. The same source built outside that ancestor had no Git metadata. The standalone action disables the SDK's ambient SourceLink repository query so an undeclared revision cannot change the output.

MSBuild also searches for configuration above the declared source root. Both standalone implementations set the nearest declared `Directory.Build.props`, `Directory.Build.targets`, and `Directory.Packages.props` explicitly. Each absent declaration disables that compiler import. The property names and lookup behavior were checked against the installed .NET SDK 8.0.421. The language-neutral fixture includes an enclosing undeclared `Directory.Build.props` so this condition is covered even in an unrelated repository.

## Verification

The pinned SDK compiled the library fixture on both sides. A private implementation edit changed the implementation digest and kept the reference digest. A public signature edit changed both. The initial paired body runtimes in seconds were 3.950/2.333, 2.691/2.446, and 2.848/2.143 for Rust and the TypeScript reference, respectively. These runs used the ticket-local compiler body and a common configuration layout. They predate the final directory-import correction.

The native compiler body also built both actual checked-in standalone projects. `Semio.Framework.Ui.Styling` took 3.403 s and `Semio.Repo.Test` took 2.440 s. Their source and configuration inputs remained byte-identical. The tracked proof used an explicit repository root and a short ticket-local receipt directory so temporary sibling staging stayed within the portable path bound.

The corrected compiler body matched all implementation and reference digests across Rust, the TypeScript reference, ordinary OS scratch, and scratch below the checkout. The fixture's enclosing undeclared configuration did not affect those results. The actual tracked styling and test assemblies rebuilt in 1.493 s and 1.783 s, matching the prior output and interface digests. Source and declared configuration bytes remained unchanged.

The integrated public candidate SHA-256 `85516dbe4c4d0faed3f4cf67e06b694e9c9bcbb66d3127497e7a074ab891b414` cancelled in 4 ms with exit 130 and no published receipt. Under the normal 2,048 MB reservation it compiled all three fixture revisions. The implementation and reference receipts were byte-identical across the two public frontends for each revision.

| Revision | Retained | Rust | Reference assembly |
|---|---:|---:|---|
| Initial | 6.823 s | 2.884 s | Baseline |
| Private body edit | 8.226 s | 2.195 s | Unchanged |
| Public signature edit | 8.761 s | 2.711 s | Changed |

The standalone fixture passed before the tracked phase exposed a separate projection defect. Git correctly ignores the generated styling palette, but the SDK project names that palette in a literal Compile Include. Both planners now preserve workspace-contained literal C# inputs even when they are absent from discovery. Wildcards continue to expand against the admitted inventory. An out-of-workspace literal and an unmatched wildcard both stay out of the plan.

The corrected official tracked plan from `ebdfeb66b1b79e831fd6268f2b4628858325ddd65c88d1916f84c0d9ea9c67bd` names exactly the compile files reported by actual MSBuild for both first-party projects, including the ignored generated C# palette. The independent Rust and TypeScript tests passed that literal-source fixture. The action package passed six Rust tests. The corrected public tracked compile passed under an ordinary 2,048 MiB grant. Styling took 2.029 seconds and Semio.Repo.Test took 1.934 seconds. All four public output and interface receipts were byte-identical to the independent compiler-body verification on the same repository inputs. The public trace is in `🗑️generated/dotnet-generated-public.log` while the ticket is open.
