# IFC4 / IFC2X3 private label property: exact fixture specification

## Pinned real input occurrences

* IFC4: standards/4️⃣4/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️official/polygonal-face-tessellation.ifc, 4203 bytes, SHA-256 a76afccde57b9c5e21d797352beb309106037fcaed261ce61fbee413c9460bea; occurrence #30, IFCBUILDINGELEMENTPROXY with GlobalId 1csV6umSb0px7vDxobGEN_. Highest record ID is 3070; existing owner history #3054.
* IFC2X3: standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/placed-extrusion.ifc, 911 bytes, SHA-256 78d86a50f53a64f44ea3256e8b26612ad7a70e0b371de2b4b1885a17bf0df1e4; occurrence #17 IFCWALL with GlobalId 0abcdefghijklmnopqrstu. Highest record ID is 17. This existing geometry fixture has $ at its required IFC2X3 IfcRoot.OwnerHistory; it cannot be claimed population-valid unchanged. The fixture builder must replace only that existing owner slot with #9014 in its private generated copy, after checking the exact original line, and keep geometry/remaining bytes intact. This is authoring test input, not a production migration.

Neither base contains IFCPROPERTYSINGLEVALUE, IFCPROPERTYSET or IFCRELDEFINESBYPROPERTIES. Append records inside DATA, immediately before its ENDSEC; assert #9001 through #9014 and listed GlobalIds are unused. The proposed IDs and four 22-character GlobalIds were checked absent in both pinned inputs; no new model has been parsed or population-validated yet.

## Positive authored additions

For IFC4 append (root owner may instead reuse #3054):

~~~step
#9001=IFCPROPERTYSINGLEVALUE('Reference',$,IFCLABEL('Reference A'),$);
#9002=IFCPROPERTYSET('0PPPPPPPPPPPPPPPPPPPPP',$,'Pset_Reference',$,(#9001));
#9003=IFCRELDEFINESBYPROPERTIES('0RRRRRRRRRRRRRRRRRRRRR',$,$,$,(#30),#9002);
~~~

For IFC2X3 append:

~~~step
#9001=IFCPROPERTYSINGLEVALUE('Reference',$,IFCLABEL('Reference A'),$);
#9002=IFCPROPERTYSET('0PPPPPPPPPPPPPPPPPPPPP',#9014,'Pset_Reference',$,(#9001));
#9003=IFCRELDEFINESBYPROPERTIES('0RRRRRRRRRRRRRRRRRRRRR',#9014,$,$,(#17),#9002);
#9010=IFCPERSON($,'Editor',$,$,$,$,$,$);
#9011=IFCORGANIZATION($,'Example Org',$,$,$);
#9012=IFCPERSONANDORGANIZATION(#9010,#9011,$);
#9013=IFCAPPLICATION(#9011,'1','Example Editor','ExampleEditor');
#9014=IFCOWNERHISTORY(#9012,#9013,$,.ADDED.,$,$,$,0);
~~~

The ' delimiter in these blocks denotes one literal STEP apostrophe; use actual apostrophes in authored data. In the generated IFC2X3 copy change #17 second argument from $ to #9014. IFC2X3 OwnerHistory ChangeAction is required, and person needs a family or given name (IFC2X3_TC1.exp:5544–5553,5601–5615,6899–6910). Check all formal and global population constraints before labeling the resulting file valid; this audit did not execute those checks.

For both editions zero-based declaration coordinates are: #9001 argument 0 Name, 1 Description, 2 NominalValue (typed IFCLABEL wrapping one string), 3 Unit; #9002 arguments 0–3 root fields and 4 HasProperties; #9003 arguments 0–3 root fields, 4 RelatedObjects, 5 RelatingPropertyDefinition. In IFC2X3 argument 4 is inherited from IfcRelDefines; in IFC4 it is declared directly. The first release edit changes only #9001 argument 2, from Reference A to a STEP-escaped Unicode label such as Täg 42; retain the wrapper and Unit. The IFC4 RelatingPropertyDefinition select must resolve to the direct #9002 reference. Source declarations: IFC4.exp:7749–7755,7850–7855,7882–7885,8574–8595; IFC2X3_TC1.exp:6030–6035,6117–6122,6147–6150,6673–6686.

## Negative fixture variants

Derive each variant independently from the positive generated input and retain its edition-valid owner history. Run population validation separately and classify deliberate malformed input as such:

1. **Direct shared property:** append #9004=IFCPROPERTYSET('0SSSSSSSSSSSSSSSSSSSSS',OWNER,'Pset_Other',$,(#9001)); substitute OWNER as $ for IFC4 and #9014 for IFC2X3. The same property is in two sets; if the full population validator accepts it, editing via #9002 must refuse because another set uses #9001. Check both direct reference and inverse-derived counts.
2. **Shared occurrence relation:** append a valid second occurrence #9005 with fresh GlobalId and compatible geometry/owner, and change #9003 RelatedObjects to (#30,#9005) or (#17,#9005). Reusing existing placement/representation only for this relation-inspection negative must not be interpreted as geometry-edit authority. The property is not private even with one relationship. Validate both target occurrences are valid IfcObject subtypes.
3. **Type ownership:** append an edition-appropriate named IfcBuildingElementProxyType or IfcWallType with HasPropertySets=(#9002) and a fresh GlobalId; declare all inherited arguments according to the edition catalog. Optionally add an edition-valid IfcRelDefinesByType to the selected occurrence. Refuse even if the ordinary occurrence relation remains present. IFC2X3 permits at most one PropertyDefinitionOf and one DefinesType (IFC2X3_TC1.exp:6141–6144): do not create a second defines-by-properties relation as the supposedly valid IFC2X3 negative. Confirm all type and global constraints by population validation.
4. **Inverse dependency:** append a distinct #9006 IfcPropertySingleValue and IfcPropertyDependencyRelationship referring to #9001 and #9006. Its inherited argument order differs: IFC4 resource-level Name/Description precede the two references; IFC2X3 references precede Name/Description/Expression (IFC4.exp:7800–7806,8799 onward; IFC2X3_TC1.exp:6068–6075). Assert no self-reference and validate. Refuse editing #9001.
5. **Deliberately malformed:** #9002 HasProperties=() violates SET [1:?], or (#9001,#9001) violates SET uniqueness; independently prove validator rejection. Also test duplicate entity ID or non-label nominal as separate malformed/unsupported cases. Do not equate any of these with schema-valid shared-owner negatives.

## Independent observables and execution contract

An actual browser/worker-generated export for each positive should be read by pinned WebIFC: schema name, product identity, relation RelatedObjects and RelatingPropertyDefinition, set HasProperties, #9001 NominalValue IFC type and Unicode text, Unit unset, unchanged geometry vertices/indices or independently derived bounds, and all unrelated raw STEP records unchanged. Use raw record coordinates as well as GetLine so the typed wrapper is checked; compare exact original and edited bytes outside the one value slot, and original bytes after undo. Test redo and persisted draft replay, both locales, stale selection and no history entry on each refused negative. A test fixture generator must report baseline and generated SHA-256, exact owner fix, validator result, and WebIFC result; synthetic expected text alone is not a real application export.

No fixture or browser was created or run by this audit. Schema validity of the proposed assembled positive and purported valid negatives is a mandatory future gate, not established here.
