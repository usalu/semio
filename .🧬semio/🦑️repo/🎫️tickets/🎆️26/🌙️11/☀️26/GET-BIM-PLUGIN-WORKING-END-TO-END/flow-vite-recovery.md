# Flow Vite config recovery

The Flow variant schema names separate serve `🟦️.ts` and release `📦️release.ts` configs. The serve entry imports `🧩️common.ts`; both that shared module and the declared release entry were missing from the live worktree and checked local lanes. They were also absent from the initially checked worker peers. Fleet `g1-server` provided both authored files. They were restored with exclusive creation and SHA-256 verification in `20261227T044456434Z-97023-j44guw`: shared config `e5a9dc5a00c7f9610712c3e48c8996a5ed600ccc48fc7b4819cff2d6ab8949d8`, release entry `a22b60c42a66e13599285d582269d2e26fcc208e82e78201b5046c906f463d28`.

The focused distribution linker traversed the serve entry (4,164 modules) and release entry (4,161 modules), with zero problems in `20261227T044509559Z-97449-7ktjpb`. This verifies the links, not a full build or running server.
