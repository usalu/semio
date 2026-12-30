# Authored profile name missing from material navigation

The official IFC4.3 fixture `🧪️fixtures/official/column-extruded-solid.ifc` (SHA-256 e5ada0a5883b0fced6128c25eac53b0b4b1cd23ad2dc3a821d24442558a98ae0) gives occurrence #210 a material assignment #220 → #219 → #205 → #203 → #202. Profile #202 is `IfcIShapeProfileDef(.AREA.,'IPE200',...)`; its authored ProfileName is IPE200. WebIFC 0.0.81 independently decoded #202.ProfileName as IPE200 (run 20261229T183816206Z-33634-nr5dag).

Current `inspectMaterials(snapshot,210n,{})` returns both correct occurrence and type paths but the #202 node has no name. The panel joins its id, IFC class, and node name, so navigating to this profile omits the authored ProfileName. The matching labels on #203 and #205 happen to also be IPE200; those belong to separate entities and do not establish #202’s name. The node reader only consults NAME and LAYERSETNAME, while IfcProfileDef declares PROFILENAME.

A narrow read-only correction can read PROFILENAME for a proven IfcProfileDef subtype only, without modifying material ownership, editing rights, or IFC bytes. It needs a red/green fixture test, schema-independent WebIFC comparison, unset/invalid and differing-name cases, and a compiled browser navigation/export regression. No ordinary file has been changed.

No official fixture in the local corpus declared IfcMaterialProfileSetUsageTapering, so its omitted end cardinal point was not selected as the concrete official-fixture case.

## Ticket-only candidate and verification

The guarded `ifc-profile-name-overlay.ts` exports `profileName(input)`, `sourceFile`, `preimage`, and `register()`. It reads declared PROFILENAME only on IfcProfileDef subtypes and after existing NAME/LAYERSETNAME precedence. Source preimage c98d9bdc2116fd22d1423fa8362a144e82c4333cbde672fc544484da433aa7ec; postimage 9314474a80a9ea2366115be8856e37ad0665c5be5c4c4efb801e4d3fe4799e05. No ordinary source was edited.

The original source failed the focused actual fixture test (20261229T183916555Z-40853-793xu0); candidate passes 3 tests / 22 assertions (20261229T184129396Z-51682-a5385b), covering source immutability, distinct and unset or malformed profile names, unchanged material names, and cyclic traversal refusal. The transformation touches no traversal, cancellation, limits, authorization, or mutation logic. Closed language-neutral vector/schema passed Ajv (20261229T184110083Z-50150-3texpq). Independent WebIFC 0.0.81 traversed the exact declared association, usage, set, member, profile and name (20261229T184110078Z-50149-2s3i4x). Strict TypeScript passed (20261229T184110091Z-50148-e68q3k).

The compiled candidate at generated/profile-name-a was built from the guarded overlay (20261229T183954906Z-44642-qzrkln; app.js SHA-256 922b6710f00823ccb2883776557c9be448d3f6ba90ea40c1ee477da028e079ae). Chromium navigated actual source occurrence #210 to profile #202, verified IPE200 in English and German, and downloaded byte-identical IFC: 1 test / 5 assertions (20261229T184034655Z-47614-0whnot). Full release composition remains with the release owner. The scoped test files, independent oracle and build driver are `ifc-profile-name-*`.
