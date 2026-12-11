# Norms IFC context and assessment evidence

## ISO 16757 interchange

An IFC4 export now creates an `IfcProject` for the catalogue and declares its `IfcProjectLibrary` and manufacturer actor through `IfcRelDeclares`. The manufacturer is an `IfcOrganization` with its authored identifier, preferred name and manufacturer role. The dictionary remains a separate library association. The exporter validates the manufacturer values against IFC length constraints and the report points to the specific input when export fails. ISO-17 traces this coverage in the exchange section. [ISO 16757-5:2025 §6.2 excerpt](https://standards.iteh.ai/catalog/standards/iso/11cac163-1770-4de9-b913-b5642ae60766/iso-16757-5-2025) [IFC4 project declarations](https://standards.buildingsmart.org/IFC/RELEASE/IFC4/ADD2_TC1/HTML/schema/ifckernel/lexical/ifcproject.htm) [IFC4 organisation and roles](https://standards.buildingsmart.org/IFC/RELEASE/IFC4/ADD2/HTML/schema/ifcactorresource/lexical/ifcorganization.htm)

The test harness compiled the current Rust exporter and Part 21 writer using fixture catalogue types. IfcOpenShell 0.8.4.post1 opened and validated three outputs against IFC4 EXPRESS, including Unicode and apostrophes, changing a manufacturer name, stable project, actor and product IDs, and a library without product types. It also checked the previous scalar property and dictionary GUID relationships. The harness rejected a missing manufacturer ID and a blank preferred name. The integrated Rust test adds a field-specific report check for excessive manufacturer name length.

The Catalogue editor exposes manufacturer ID and preferred name in English and German. The new ID event has a sparse diff and inverse, with TypeScript and Ajv witnesses for the operation and fixture. The current TypeScript snapshot codec exported and reopened the edited ID and Unicode name in a SQLite archive. An independent SQLite query confirmed both values. Native editor and event replay execution remain pending. [Authoring verification](iso16757-manufacturer-authoring-2026-12-10.md)

The built-in valve catalogue still lacks authored Type 5 recognition evidence. The example test now expects that result alongside the unverified catalogue view, and the example label describes its contents. Full ISO catalogue-view conformity and IFC import remain open. The Play download audit identifies the existing retained output mechanism and the resumable exporter work needed for a file-download action. [Download audit](ifc-play-download-audit.md)

## EN 1997 footing eccentricity

The rectangular footing checks apply the one-third trigger independently to each axis and omit the former unsupported elliptical criterion. Catalogue cases can record the special precaution assessment and reference. The project footing keeps the trigger unverified while the evidence link is missing. The production review function passed 40 isolated Rust comparisons against the independent decimal.js witness. [Evidence, implementation and limitations](en1997-eccentricity-2026-12-10.md)

## DIN 18599 solar basis

The report identifies the missing ratio of transparent area to gross element area, including elements whose actual g-value is zero when the reference building can use a nonzero value. Heating demand, installed cooling and primary energy retain numerical estimates and report the incomplete basis without generating remedies from those estimates. A building without cooling equipment still receives the inapplicable cooling result. The Monthly Balance window displays the localised explanation with its estimates. A pinned Rust harness verified the shared predicate and the relevant production status and remedy branches in three scenarios. The accessible 2018 provision establishes the ratio and defaults. The accessible 2025 material identifies the relevant provision and does not establish those defaults for that edition. Authored ratio inputs and the verified production calculation remain open. [Source and implementation evidence](din18599-solar-frame-factor-evidence-2026-12-10.md)

## Native and Play validation

Current catalogue verification passed for all 15 standards, 112 bilingual sections and 985 clause trace rows. The overview exposes 33 remaining unmodelled requirement groups.

The ISO Cargo request remained at actor type generation for more than 14 minutes and was cancelled. No Cargo compilation of the package occurred. The three local framework directories had reverted to mode 0666 together and were restored to 0755 again after checking ownership, inode and path type. The process that changed the permissions remains unidentified. [Permission relapse audit](replica-permissions-relapse-2026-12-10.md)

The configured Play site responds, but the available response is dated 1 October 2026 and the deployment cannot be tied to the current worktree. No configured local Play test origin responded. [Play readiness audit](norm-play-origin-readiness-2026-12-10.md)
