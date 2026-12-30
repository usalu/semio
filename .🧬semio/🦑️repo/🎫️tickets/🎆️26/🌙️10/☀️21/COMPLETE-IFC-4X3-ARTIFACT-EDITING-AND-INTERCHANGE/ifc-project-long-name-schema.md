# IFC4 / IFC2X3 project LongName schema check

Read-only review of the complete pinned EXPRESS editions; no code, build or browser was changed or run. “Unique” below means exactly one applicable declaration, not a uniqueness constraint on the value.

## Declarations and clear

In IFC4, IfcProject at IFC4.exp:7713–7722 is a subtype of IfcContext. IfcContext:4558–4571 declares exactly one explicit, nonderived LongName : OPTIONAL IfcLabel at 4564. The inherited IfcRoot explicit fields are at 8885–8895 and IfcObjectDefinition:7033–7047 adds no explicit field; IfcContext.ObjectType precedes LongName, so a simple IfcProject has LongName at zero-based STEP argument 5. IfcLabel is STRING(255) at 197–198.

In IFC2X3, IfcProject:5993–6005 is a subtype of IfcObject and itself explicitly declares one nonderived LongName : OPTIONAL IfcLabel at 5995. IfcRoot:6899–6910 supplies four explicit fields; IfcObjectDefinition:5409–5419 adds none and IfcObject:5392–5407 adds ObjectType. Thus the simple IfcProject LongName is likewise zero-based argument 5. The pinned IFC2X3 IfcLabel is unbounded STRING at 173–174; IFC4’s 255-character bound must not be imposed as an IFC2X3 schema rule.

A case-insensitive whole-file word search in both complete pinned EXPRESS files returned LongName only at declarations (receipt 20261228T171624739Z-71764-vwznmo). There are no direct LongName references in WHERE expressions or global rules in those files. IfcProject’s own IFC4 HasName/CorrectContext/NoDecomposition and IFC2X3 WR31/WR32/WR33 address Name, representation contexts and decomposition, not LongName. This supports intrinsic EXPRESS safety of clearing this optional field; it is not proof of compliance with external MVD, implementation agreements, indirect generic introspection, or other application-specific rules.

## Scope and current owner

IFC4 IfcProjectLibrary:7724–7726 also inherits the context declaration. Additional IFC4 declarations occur at IfcBuildingSystem:3905, IfcDistributionSystem:5050, IfcSpaceType:9208, IfcSpatialElement:9220, IfcSpatialZoneType:9273 and IfcZone:10784. IFC2X3 has another declaration on IfcSpatialStructureElement:7177. Admit the exact IfcProject entity explicitly, not all IfcContext/project-library or all LongName-bearing entities. Existing R143 owner guards currently admit only IFC4 IfcSpatialElement or IFC2X3 IfcSpatialStructureElement (name-owner.ts:20 in each edition). The inherited declaration is not by itself authorization to widen those other scopes.

Existing neutral LongName fixture paths in ifc-earlier-long-name-cases.json include IFC4 polygonal-face-tessellation.ifc project #3061 and IFC2X3 official-architecture.ifc project #13; both have unset LongName at argument 5 (receipt 20261228T171736190Z-73760-bm1qcr). Verify source bytes, declaration metadata, exactly one entity and type before writing test expectations; do not infer identity merely from the slot.

## Commit-independent pins

Schema paths relative to ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/:
- 4️⃣4/🪆️subsets/✳️any/🧬️schema/📚️catalog/IFC4.exp: SHA-256 a3e46d39a85c2b683e7167572165d74b4ff6f8ef7e7c1e7f314a4980a63c9edb.
- 🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📚️catalog/IFC2X3_TC1.exp: SHA-256 bf89eda341bccec041df37dffb79f0b8d4e3d5411d07541560d05bf69d53fc3a.

Current source-byte SHA-256 observations (20261228T171636519Z-72064-nn16eq), same root:
- 4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts: 59bf840faf6e0e5e8ed4a29c9bbd791b34c42e9ae8427cf0c2e75771203c7db3.
- 🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts: 60d74e52993e2563ba46ea8ed0bef71a47bb62798c26b931d522e1eb57796788.
- 🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition.ts: 026b7b425a12e5930bafc002357075e9d2b58606ab95d4a108e5a40f38e34ce0.
- 🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-worker.ts: 1243794edb55c9bbf99ae4af5461cb7d194c2d183fb8bff82ac44ef662d8f03c.

The latter two match the authenticated R143 worker-bootstrap plan postimages (20261228T171708930Z-73087-s5txwx). The owner hashes above are observed source pins, not independently established by that three-file plan. R143 Pages eight-file manifest from its release report is 5b3954bb30a268c869293b1519de4693a1d5e93e67de9ebf80bef64e710a687d.
