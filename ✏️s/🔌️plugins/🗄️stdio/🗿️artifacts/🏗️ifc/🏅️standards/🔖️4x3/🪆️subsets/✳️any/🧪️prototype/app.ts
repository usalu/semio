import {addCertifiedIfcTypeSolids} from "../🚪️io/geometry/certified-type-solid.ts";
import {addProvedAdvancedSolids} from "../🚪️io/geometry/certified-placed-preview.ts";
import {IfcWorkerLivenessError} from "./ifc-worker-liveness.ts";
import {readColumnDepthLexeme} from "../../../../../🔎️details/✏️edit/column-depth-lexeme.ts";
import {depthLengthSymbol,type DepthLengthUnit} from "../../../../../🔎️details/✏️edit/depth-length-unit.ts";
import {inspectRoleWire} from "./ifc-wire-role.ts";
import {inspectCapPanel} from "./ifc-cap-panel-source.ts";
import {readIfcAuthoredCapWorld} from "../🚪️io/geometry/authored-cap-world.ts";
import {ifcSourceIdentity,IFC_SOURCE_IDENTITY_MAX_UNITS} from "./source-identity.ts";
import {createEarlierPropertyPanel,type EarlierPropertySwitch} from "./earlier-property-panel.ts";
import { ifcCheckpoint, ifcNumber, ifcReal, parseIfc4x3Step, writeIfc4x3StepChunks, type IfcIoControl } from "../🚪️io/step.ts";
import { IfcUtf8Error, readIfcUtf8, runIfcIoSteps } from "../🚪️io/control.ts";
import {inspectAxisLines,type AxisLine} from "./axis-preview.ts";
import {inspectSelectedDirectrix} from "./directrix-preview.ts";
import { extractIfc4x3Triangles, type IfcExchangeDiagnostic, type IfcTriangleMesh } from "../🚪️io/geometry.ts";
import { previewIfc4x3Type } from "../🚪️io/type-preview.ts";
import { IfcEditHistory, type IfcEditEvent } from "../🧬️schema/🧬️mutations/🟦️.ts";
import { ifc4x3Catalog, ifcAttributeDeclarations, ifcIsSubtype, type IfcTypeExpression } from "../🧬️schema/📚️catalog/🟦️.ts";
import type { IfcSnapshot, IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import { checkIfcValueDomainSteps } from "../../../../../📚️catalog/⚖️domain/🟦️.ts";
import { clipSectionTriangle, type SectionPlane } from "./section.ts";
import { inspectGridAxisTags, prepareGridAxisTag, type GridAxisTag } from "./grid-axis-tags.ts";
import {visibleVertexCandidates,type KeyboardVertex} from "./keyboard-vertices.ts";
import {publishSelectedOwned} from "./selected-owned.ts";
import { drawMeasurement, drawPreview, pickReferenceGrid, placeReferenceGridLabel, measureReferenceGrid, type ReferenceGridMeasureTarget, focusPreviewBounds, paintPreviewFaces, previewProjection, snapVisibleVertexSteps, type Camera, type MeshBounds, type Point, type PreviewFace, type ViewTexture } from "./render.ts";
import { canRetainIfcTypeTextures, createIfcTexturePreviewSource, prepareTextures, type PreviewTextures, type TexturePreviewSource } from "./texture.ts";
import { PreviewPickIndex } from "./pick-index.ts";
import { IfcZipError, ifcZipEnglish, ifcZipMemberName, unwrapIfcFile, writeIfcZip, type IfcZipReason } from "../🚪️io/ifc-zip.ts";
import { hostContinuations } from "@semio-tech/framework-async/continuation";
import { createBlankIfc, detectIfcEditionAsync, IfcEditionDetectError, IfcEditionResponseError, IfcWorkerUnavailableError, EditionSession, isIfcEdition, readIfc4x3WorkerPreview, type EditionChange, type EditionEdit, type EarlierIfcEdition } from "./edition.ts";
import { beamDimensionsDiff, roundDimensionsDiff, inspectExtrusionDepth, validRectangularExtrusionPreview, validRoundColumnPreview, type BeamSection, type ExtrusionDepth } from "./extrusion.ts";
import { inspectLocalPlacement, localPlacementMutation, placementCoordinates, type LocalPlacement } from "./local-placement.ts";
import {inspectSectionStationEdit,sectionStationDiff,sectionStationIssue,type IfcSectionStationEdit} from "./section-station-edit.ts";
import {inspectDiskRadius,diskRadiusDiff,type IfcDiskRadiusEdit} from "./disk-radius-edit.ts";
import { rotateIfc4x3LocalPlacement } from "./local-rotation.ts";
import { duplicateIfc4x3WallDiff, duplicateIfc4x3BeamDiff, duplicateIfc4x3ColumnDiff, duplicateIfc4x3SlabDiff, inspectIfc4x3SlabDimensions, inspectIfc4x3WallDimensions } from "./duplicate-wall.ts";
import { deleteIfc4x3OccurrenceDiff, removeWallOpeningDiff } from "./delete-occurrence.ts";
import { inspectSpatialIndex, type SpatialIndex } from "./spatial-index.ts";
import { inspectIfc4x3SlabOpening, type SlabOpeningInspection } from "./slab-opening.ts";
import { inspectIfc4x3RectangularSlabCutTarget, insertIfc4x3RectangularSlabCut, insertIfc4x3RectangularSlabRecess, removeIfc4x3RectangularSlabCut } from "./slab-cut.ts";
import { createIfc4x3WallDiff, editIfc4x3WallOpeningSteps, inspectIfc4x3MovableOpeningSteps, moveIfc4x3FilledWallOpeningSteps, inspectIfc4x3FillingThicknessSteps, editIfc4x3FillingThicknessSteps, insertIfc4x3DoorFillingSteps, insertIfc4x3WindowFillingSteps, insertIfc4x3WallOpeningSteps, insertIfc4x3WallSteps, listIfc4x3PrismStoreysSteps } from "../🧬️schema/🏗️authoring/wall.ts";
import { createIfc4x3PropertyDiffSteps } from "../🧬️schema/🏗️authoring/property.ts";
import { newIfcGlobalId } from "./global-id.ts";
import { captureDraftCamera, captureIfcDraft, ifcDraftStorageEncoding, type StoredIfcDraft } from "./draft-store.ts";
import draftSchema from "./draft-store.schema.json";
import { RecoveryRecorder, type RecoveryWriter } from "./recovery-recorder.ts";
import { createRecoveryPanel } from "./recovery-panel.ts";
import { RECOVERY_MAX_COMMANDS, appendRecovery, discardRecovery, listRecoveries, readRecovery, readRecoveryBatch } from "./recovery-journal.ts";
import { appendDraft, listDocuments, listDrafts, readDraft, DraftConflict, type Metadata, type DocumentCursor } from "./draft-history.ts";
import { commandsFromIfcHistory, readEditionDraftCommands, replayIfcDraft } from "./draft-replay.ts";
import { connectViewportInput, initialCamera, viewportDirection } from "./viewport-input.ts";
import { refreshPropertyNominal, authoredPropertyValue, editPropertyScalar, inspectScalarProperties, numericPropertyInputLimit, propertyMeasureError, propertyScalar, type ScalarProperty } from "./properties.ts";
import { inspectMaterials, type IfcMaterialInspection } from "./material-inspector.ts";
import { createMaterialAssignmentDiff, reassignMaterialDiff, removeMaterialAssignmentDiff } from "./material-authoring.ts";
import {equalIfcValueSteps,runIfcEditAsync,type IfcDiff} from "../🧬️schema/🔺️diff/🟦️.ts";
import { createMaterialPanel, type MaterialEdit } from "./material-panel.ts";
import { inspectIfc4x3Source, planIfc4x3SourceHistory, spliceIfc4x3SourceBlob, type IfcCandidateSource } from "./source-edits.ts";

const labels = {
  en: {
    sample: "Open sample wall", file: "Open IFC file", export: "Export IFC", exportZip: "Download IFCZIP", cancel: "Cancel",
    newEdition: "IFC edition", newChoose: "Choose an edition", newDocument: "New document",
    edit: "Edit entity", entity: "Entity", field: "Field", name: "Name", description: "Description",
    objectType: "Object type", tag: "Tag", longName: "Long name", apply: "Apply", unset: "Unset value", emptyField: "Not set",
    undo: "Undo", redo: "Redo", undoing: "Undoing edit", redoing: "Redoing edit",
    note: "Select a surface to edit its entity. Drag to orbit, Shift-drag to pan, or use the camera controls.",
    view: "3D model preview", opening: "Reading IFC", buildingGeometry: "Building IFC geometry", snapshotPlanning: "Preparing IFC model for transfer", snapshotTransfer: "Receiving IFC model", preview: "Preparing preview", applying: "Applying edit",
    saving: "Writing IFC", savingPreview: "Preparing PNG", downloadPreview: "Download view as PNG", previewPngError: "The view could not be saved as PNG.", ready: "Ready", empty: "No supported geometry", gridReady: "Reference grid visible", cancelled: "Cancelled",
    previewing: "Preparing type geometry", typeOpen: "Preview type geometry", typeClose: "Return to model",
    typeReady: "Type geometry", typeEmpty: "No supported type geometry",
    typeLimit: "Geometry only",
    typeTexture: "Pixel texture · Stored colors · Solid verification omitted",
    textureTransform: "Texture transform unsupported", textureRefused: "Some textures could not be displayed",
    search: "Find entity by STEP ID, GlobalId, type or name", searching: "Searching entities", searchEmpty: "No matching entities",
    searchPrevious: "Previous results", searchNext: "Next results", searchSelected: "Selected entity",
    editionName: "Name, Description, Object type and Tag editing", limited: "Geometry preview reached its limit",
    metadata: "Document metadata", documentName: "IFC file name", documentApply: "Apply file name",
    materialDraft:"Apply or reset the material name before closing.",
    inspectGeometry: "Inspect geometry", inspecting: "Inspecting geometry", extrusionDepth: "Extrusion depth (model units)",
    beamLength: "Beam length (model units)", beamProfileWidth: "Section width (model units)", beamProfileHeight: "Section height (model units)",
    beamSectionUnrepresentable: "The edited beam section cannot be safely displayed.", columnSectionUnrepresentable: "The edited column section cannot be safely displayed.", beamDimensionsApply: "Apply dimensions", beamSectionUnavailable: "This profile does not have editable section dimensions.", beamSectionOrigin: "The section origin stays fixed when dimensions change.",
    extrusionApply: "Apply depth", extrusionUnavailable: "No independently editable extrusion",
    placementLabel: "Position relative to parent (model units)", placementApply: "Apply position",
    placementUnavailable: "No independently editable placement",
    rotationDegrees: "Rotation about parent Z (°)", rotationApply: "Rotate occurrence",
    rotationUnavailable: "The orientation of this placement cannot be edited.",
    windowFill: "Fill opening with window", windowApply: "Create window", windowName: "Window name", windowDepth: "Glazing thickness (m)",
    fillKind: "Filling type", fillDoor: "Door", fillWindow: "Window",
    doorFill: "Fill opening with door", doorApply: "Create door", doorName: "Door name", doorDepth: "Panel thickness (m)",
    doorThickness: "Use a positive panel thickness no greater than the opening depth.",
    openingStale: "The selection changed while the edit was being prepared. Inspect the opening again.",
    slabRemoveConfirm: "I want to remove this slab opening.", slabRemoveApply: "Remove slab opening",
    slabRemoveUnavailable: "This opening cannot be removed without affecting other IFC data.",
    slabOpeningInspect: "Inspect slab opening", slabOpeningUnsupported: "This slab opening has unsupported or ambiguous geometry.",
    slabOpeningsTitle: "Slab openings", slabOpeningGo: "Inspect opening", slabHostGo: "Select slab", slabPrevious: "Previous openings", slabNext: "Next openings",
    slabHost: "Slab", slabRelation: "Void relationship", slabProfile: "Profile", slabType: "Opening type",
    slabCutTitle: "Cut slab opening", slabCutApply: "Create slab opening",
    slabCutMode: "Cut type", slabCutThrough: "Through opening", slabCutRecess: "Top recess", slabCutDepth: "Recess depth (m)", slabCutDepthInvalid: "Use a positive recess depth smaller than the slab thickness.",
    slabCutX: "Centre X (m)", slabCutY: "Centre Y (m)", slabCutLength: "Opening X size (m)", slabCutWidth: "Opening Y size (m)",
    slabCutUnavailable: "The slab body or an existing opening is outside the supported rectangular scope.",
    slabCutOutside: "Place the opening inside the slab.", slabCutInvalid: "Use finite centre coordinates and positive opening dimensions.",
    slabCutOverlap: "Keep the new opening separate from existing slab openings.",
    slabCutStale: "The slab changed. Reopen this panel to read its current dimensions.",
    slabCircle: "Circular", slabRectangle: "Rectangular", slabRecess: "Recess", slabOpening: "Opening", slabUnspecified: "Unspecified",
    slabPlacement: "Placement", slabIndependent: "Independently placed", slabHostRelative: "Relative to the slab",
    slabRadius: "Radius (m)", slabProfileX: "Profile X (m)", slabHeight: "Profile Y (m)", slabDepth: "Extrusion depth (m)",
    fillingDepthEdit: "Edit panel thickness", fillingDepthApply: "Apply panel thickness", fillingDepthOpening: "Opening",
    fillingDepthUnavailable: "This filling does not have a supported, exclusively owned panel.",
    fillingDepthStale: "The filling changed. Reopen this panel to read its current thickness.",
    doorUnavailable: "This opening needs a supported wall and a single building storey before a filling can be added.",
    filledOpeningMove: "Move filled opening", filledOpeningApply: "Move opening and filling",
    includedFilling: "moves with the opening",
    openingEdit: "Edit opening", openingEditApply: "Apply opening edit", openingEditHost: "Host wall",
    openingEditUnsupported: "This opening cannot be resized or moved safely.", openingEditRetry: "Reopen this panel to inspect the opening.",
    openingCreate: "Create opening", openingX: "Wall X (m)", openingY: "Wall Y (m)", openingZ: "Bottom height (m)",
    openingLength: "Opening width (m)", openingThickness: "Cut depth (m)", openingHeight: "Opening height (m)",
    openingInvalid: "Enter finite coordinates and positive opening dimensions.",
    openingOutside: "Place the opening inside the wall and extend its cut through both wall faces.",
    openingUnsupported: "Opening creation requires a supported rectangular wall and verifiable existing cuts.",
    openingOverlap: "Openings cannot overlap or share an edge.",
    openingLimit: "The editor supports up to 255 openings per wall.",
    openingUnits: "The dimensions cannot be expressed in the model’s declared length unit.",
    openingPreview: "The wall opening could not be previewed",
    duplicateSlab: "Duplicate slab", slabDuplicateUnavailable: "This slab cannot be duplicated safely with its current geometry or relationships.", slabDuplicateStale: "The document or selection changed. Review the slab and retry.", slabSectionUnrepresentable: "The edited slab cannot be safely displayed.", slabDimensionsUnavailable: "These slab dimensions cannot be edited safely.", wallDimensionsUnavailable: "These wall dimensions cannot be edited safely.", wallSectionUnrepresentable: "The edited wall cannot be safely displayed.", duplicateColumn: "Duplicate column", columnDuplicateUnavailable: "This column cannot be duplicated safely with its current geometry or relationships.", columnDuplicateStale: "The document or selection changed. Review the column and retry.", duplicateWall: "Duplicate wall", duplicateBeam: "Duplicate beam", beamDuplicateUnavailable: "This beam cannot be duplicated safely with its current geometry or relationships.", duplicateX: "Parent X offset (model units)", duplicateY: "Parent Y offset (model units)",
    duplicatePlacement: "Duplicating this wall requires an independently editable placement.",
    duplicateAssociation: "The wall has relationships outside the supported copy scope.",
    duplicateRepresentation: "Duplicating this wall requires a supported direct extrusion.",
    duplicateContainment: "Duplicating this wall requires one spatial container.",
    deleteOccurrence: "Delete occurrence", confirmDeletion: "Delete the selected occurrence? You can undo this edit.",
    deleteBlocked: "This occurrence has a relationship the editor cannot safely remove.",
    refineOpenings: "Refine opening preview", refiningOpenings: "Refining opening preview",
    spatialOpen: "Browse model hierarchy", spatialTitle: "Model hierarchy", spatialUp: "Go to parent",
    spatialChildren: "Show contents", spatialPrevious: "Previous entries", spatialNext: "Next entries",
    spatialPreparing: "Reading model hierarchy", spatialEmpty: "No model entries",
    prismStorey: "Destination storey", prismChooseStorey: "Choose a storey",
    prismTitle: "Create element", prismKind: "Element type", prismWall: "Wall", prismSlab: "Slab", prismColumn: "Column", prismRoundColumn: "Round column", prismRadius: "Radius (m)", roundColumnStale: "The document or destination changed. Review the column and retry.", prismBeam: "Beam", beamCreate: "Create beam", beamDefault: "New beam", beamWidth: "Section width (m)", beamHeight: "Section height (m)", beamX: "Centre X (m)", beamY: "Centre Y (m)", beamNote: "The beam runs along storey X, with its bottom at the storey elevation.", beamStale: "The document or destination changed. Review the beam and retry.",
    wallCreate: "Create wall", wallDefault: "New wall", slabCreate: "Create slab", slabDefault: "New slab",
    columnCreate: "Create column", columnDefault: "New column", prismName: "Element name",
    wallLength: "Length (m)", wallThickness: "Thickness (m)", wallHeight: "Height (m)",
    slabWidth: "Width (m)", slabThickness: "Slab thickness (m)", columnWidth: "Section width (m)", columnDepth: "Section depth (m)",
    wallX: "Storey X (m)", wallY: "Storey Y (m)",
    projectDefault: "Project", siteDefault: "Site", buildingDefault: "Building", storeyDefault: "Storey",
    draftPreviousDocuments: "Previous documents", draftPreviousRevisions: "Newer revisions", draftReplaceAccept: "Replace open model", draftReplaceCancel: "Keep open model", draftBrowsing: "Loading local drafts", draftCopy: "Save as separate local copy", draftChooser: "Local draft history", draftDocuments: "Documents", draftRevisions: "Revisions", draftNextDocuments: "Next documents", draftNextRevisions: "Older revisions", draftOpen: "Open selected revision", draftClose: "Close", draftEmpty: "No local drafts", draftSelect: "Choose a document and revision", draftLoading: "Loading local drafts", draftConflict: "Draft changed in another tab. Your edits remain open; reopen history or save a separate copy.", draftReplacementLimit: "Input is too large to safely replace the model; shorten or apply it first.", draftReplace: "Replace the current open model? Unsaved edits will be lost.", draftOrigin: "Restored revision", draftPending: "Save to create a new revision",
    draftSave: "Save local draft", draftResume: "Restore local draft", draftSaving: "Saving local draft",
    draftSaved: "Local draft saved", draftRestored: "Local draft restored", draftMissing: "No local draft saved",
    openingDraftLimit: "Input is too large to safely create the opening; shorten or apply it first.", openingDraftStale: "The opening request is no longer current.", historyDraftLimit: "Input is too large to safely undo or redo; shorten or apply it first.", historyStale: "The history request is no longer current.", findingInspect: "Inspect", propertyDirty: "Discard unapplied property input and switch properties?", propertyDraftLimit: "Input is too large to switch properties; shorten or apply it first.", fieldDirty: "Discard unapplied text and switch fields?", fieldDraftLimit: "Input is too large to switch fields; shorten or apply it first.", findingDirty: "Discard unapplied input and inspect another entity?", findingKeep: "Keep editing", findingDiscard: "Discard input", findingDraftLimit: "Input is too large to inspect another entity; shorten or apply it first.", findingStale: "The diagnostic is no longer current.", findingTitle: "Diagnostics", findingSweptPreview: "The bent sweep is shown as a sampled surface.", findingOpenSpace: "An open space profile polyline prevents this geometry from being previewed.", findingCompositeSample: "A curved profile is shown as a sampled surface preview.", findingAdvancedSelf: "A B-spline boundary is declared self-intersecting; its shape has not been validated.", findingAdvanced2d: "A B-spline boundary uses 2D control points with 3D edge vertices; a validated mapping is required.", findingAdvancedPolyline: "A boundary polyline uses 2D points with 3D edge vertices. The preview needs a verified mapping between them.", findingWarning: "Warning", findingError: "Error", findingProfileRecovery: "Preview uses the only closed traversal for conflicting trim and segment directions.", findingLinearFallback: "Preview uses the authored Cartesian fallback for linear placement; it is not independently verified.",
    findingPrevious: "Previous diagnostics", findingNext: "Next diagnostics",
    frame: "Drawing preview", frameStop: "Stop drawing",
    diagnostics: "diagnostics", error: "Could not complete the IFC operation", encoding: "The IFC file contains invalid UTF-8", editionMalformed: "The IFC header is malformed", editionLimit: "The IFC header exceeds the parsing limit", editionUnsupported: "The IFC schema is unsupported or ambiguous", editionDetect: "Reading IFC header", editionHeader: "Checking IFC header",
    archive: "Could not open IFCZIP", archiveWrite: "Could not write IFCZIP",
    left: "Orbit left", right: "Orbit right", up: "Orbit up", down: "Orbit down", plus: "Zoom in", minus: "Zoom out",
    pan: "Pan", fit: "Fit view", focusSelection: "Fit selection",
    section: "Section view", sectionEnabled: "Enable section", sectionAxis: "Section axis", sectionSide: "Keep side", sectionPositive: "Positive", sectionNegative: "Negative", sectionOffset: "Section position (m)", sectionError: "Section could not be displayed", previewFrameError: "Preview could not be drawn. Use Fit view to try again.",
    directrixPreview: "Preparing swept directrix", directrixToggle: "Show selected swept directrix", directrixInfo: "Shows the selected bar’s source centerline through surfaces; it is not editable geometry. Unavailable in section or type views.", directrixUnavailable: "The selected directrix cannot be displayed.", directrixStale: "The model or selection changed; try again.", referenceAxes: "Show reference axes", axisUnsupported: "Some reference axes are unsupported.", axisEmpty: "No reference axes in this model.", axisLimit: "Too many reference axes to display.", axisStale: "The model changed; try reference axes again.", axisFailed: "Could not display reference axes.", referenceAxesInfo: "Dashed reference axes show through surfaces. Select a grid by clicking an exposed line. Unavailable in section and type views.",
    inspectorWidth: "Inspector width",
    wireframe: "Wireframe",
    surfaceEdges: "Surface edges",
    direction: "View direction", orbit: "Orbit", top: "Top (XY)", bottom: "Bottom (XY)", front: "Front (XZ)", back: "Back (XZ)", side: "Right (YZ)", leftSide: "Left (YZ)",
    isolate: "Isolate selection", showAll: "Show full model", isolating: "Isolating IFC geometry", isolated: "Isolated",
    hideSelection: "Hide selection", showSelection: "Show selection", showHidden: "Show hidden objects",
    changingVisibility: "Updating visible objects", hiddenObjects: "hidden",
    emptyIsolation: "This selection has no visible geometry.",
    measure: "Measure distance", measureCenter: "Use viewport center", measureClear: "Clear measurement", measureSnap: "Snap to visible vertices (solid, surface edges off)", measureSnapFallback: "Last point: free surface point (no verified vertex)", measureVertexSnapped:"Last point: original mesh vertex", measureVertexPrevious:"Previous visible vertex", measureVertexNext:"Next visible vertex", measureVertexUse:"Use visible vertex", measureVertexReady:"Visible vertex", measureVertexHint:"Press Enter to use", measureVertexLoading:"Checking visible vertices", measureVertexLimited:"Too many vertices to check safely", measureVertexNone:"No verified visible vertex",
    measureKeyboard: "With snap on, V selects the next visible vertex and Shift+V the previous one. Shift+arrow keys pan. Enter uses the selected vertex or viewport center. Escape ends measurement.",
    gridInspect:"Inspect grid axes", gridAxis:"Grid axis", gridTag:"Axis tag", gridApply:"Apply axis tag", gridUnset:"Unset axis tag", gridReset:"Reset tag draft", gridPrevious:"Previous grid axes", gridNext:"Next grid axes", gridConflict:"The axis changed. Reset the draft to edit it again.", gridRefresh:"Inspect the grid again after the model changes.", gridEmpty:"This grid has no supported axis tags.", gridShared:"This axis is shared and can only be inspected.", gridInvalid:"The axis tag is invalid or too long.", gridStale:"The grid axis changed. Inspect it again.",
    measureTarget:"Measurement target", measureSurface:"Surface", measureReferenceGrid:"Reference grid",
    measureGrid:"Choose two points on visible grid lines. Nearby endpoints snap into place.", measureGridMiss:"No visible grid line at this point.",
    measureFirst: "Choose the first point", measureSecond: "Choose the second point",
    measureUnverified: "To measure distances, the editor needs verified project length units and a shared geometry context.",
    measureMiss: "No surface at this point", measureRange: "Distance exceeds the supported range",
    dropFile: "Drop IFC file", dropSingle: "Drop one IFC file",
    inspectProperties: "Inspect properties", inspectingProperties: "Reading IFC properties", inspectingMaterials: "Reading IFC material assignments",
    materialAssignmentUnavailable: "This occurrence already has a material assignment or its material links are ambiguous.",
    materialSelectionUnavailable: "The selected IFC material is unavailable.",
    property: "Property", propertyValue: "Property value", propertyApply: "Apply property value",
    propertyTrue: "True", propertyFalse: "False", propertyUnknown: "Unknown",
    propertyEmpty: "No supported properties or quantities", propertyShared: "Shared property", propertyTypeOrigin: "Type", propertyTypeOpen: "Open type",
    quantityFormula: "Quantity formula", quantityRange: "Enter a quantity of zero or greater.",
    propertyPrevious: "Previous properties", propertyNext: "Next properties",
    propertyCreate: "Add custom property", propertySet: "Property set", propertyName: "Property name", propertyType: "Property type",
    propertyTypeChoice: "Choose a type", propertyTypeText: "Text", propertyTypeInteger: "Integer", propertyTypeReal: "Decimal",
    propertyTypeIdentifier: "Identifier", propertyTypeMultiline: "Multiline text",
    propertyTypeBoolean: "Boolean", propertyTypeLogical: "Logical (three values)", propertyDuplicate: "A property with this name already exists in the set.",
    propertySetUnavailable: "This property set is shared, inherited, or ambiguous.",
    propertySetReserved: "Choose a property set name without the reserved Pset_ or Qto_ prefix.",
  },
  de: {
    sample: "Beispielwand öffnen", file: "IFC-Datei öffnen", export: "IFC exportieren", exportZip: "IFCZIP herunterladen", cancel: "Abbrechen",
    newEdition: "IFC-Version", newChoose: "Version auswählen", newDocument: "Neues Dokument",
    edit: "Objekt bearbeiten", entity: "Objekt", field: "Feld", name: "Name", description: "Beschreibung",
    objectType: "Objekttyp", tag: "Kennzeichen", longName: "Langname", apply: "Übernehmen", unset: "Wert entfernen", emptyField: "Nicht gesetzt",
    undo: "Rückgängig", redo: "Wiederholen", undoing: "Änderung wird rückgängig gemacht", redoing: "Änderung wird wiederholt",
    note: "Eine Fläche auswählen, um ihr Objekt zu bearbeiten. Ziehen zum Drehen, Umschalt-Ziehen zum Verschieben oder die Kameratasten verwenden.",
    view: "3D-Modellvorschau", opening: "IFC wird gelesen", buildingGeometry: "IFC-Geometrie wird erstellt", snapshotPlanning: "IFC-Modell wird für die Übertragung vorbereitet", snapshotTransfer: "IFC-Modell wird übertragen", preview: "Vorschau wird vorbereitet", applying: "Änderung wird übernommen",
    saving: "IFC wird gespeichert", savingPreview: "PNG wird vorbereitet", downloadPreview: "Ansicht als PNG herunterladen", previewPngError: "Die Ansicht konnte nicht als PNG gespeichert werden.", ready: "Bereit", empty: "Keine unterstützte Geometrie", gridReady: "Referenzraster sichtbar", cancelled: "Abgebrochen",
    previewing: "Typgeometrie wird vorbereitet", typeOpen: "Typgeometrie anzeigen", typeClose: "Zurück zum Modell",
    typeReady: "Typgeometrie", typeEmpty: "Keine unterstützte Typgeometrie",
    typeLimit: "Nur Geometrie",
    typeTexture: "Pixeltextur · Gespeicherte Farben · Volumenkörperprüfung fehlt",
    textureTransform: "Texturtransformation wird nicht unterstützt", textureRefused: "Einige Texturen konnten nicht angezeigt werden",
    search: "Objekt nach STEP-ID, GlobalId, Typ oder Name suchen", searching: "Objekte werden gesucht", searchEmpty: "Keine passenden Objekte",
    searchPrevious: "Vorherige Ergebnisse", searchNext: "Nächste Ergebnisse", searchSelected: "Ausgewähltes Objekt",
    editionName: "Bearbeitung von Name, Beschreibung, Objekttyp und Kennzeichen", limited: "Die Geometrievorschau hat ihr Limit erreicht",
    metadata: "Dokumentmetadaten", documentName: "IFC-Dateiname", documentApply: "Dateinamen übernehmen",
    materialDraft:"Materialnamen vor dem Schließen übernehmen oder zurücksetzen.",
    inspectGeometry: "Geometrie untersuchen", inspecting: "Geometrie wird untersucht", extrusionDepth: "Extrusionstiefe (Modelleinheiten)",
    beamLength: "Trägerlänge (Modelleinheiten)", beamProfileWidth: "Querschnittsbreite (Modelleinheiten)", beamProfileHeight: "Querschnittshöhe (Modelleinheiten)",
    beamSectionUnrepresentable: "Der geänderte Trägerquerschnitt kann nicht sicher dargestellt werden.", columnSectionUnrepresentable: "Der geänderte Stützenquerschnitt kann nicht sicher dargestellt werden.", beamDimensionsApply: "Abmessungen übernehmen", beamSectionUnavailable: "Bei diesem Profil sind die Querschnittsabmessungen nicht bearbeitbar.", beamSectionOrigin: "Beim Ändern der Abmessungen bleibt der Querschnittsursprung fest.",
    extrusionApply: "Tiefe übernehmen", extrusionUnavailable: "Keine einzeln bearbeitbare Extrusion",
    placementLabel: "Position relativ zur übergeordneten Platzierung (Modelleinheiten)", placementApply: "Position übernehmen",
    placementUnavailable: "Keine einzeln bearbeitbare Platzierung",
    rotationDegrees: "Drehung um die übergeordnete Z-Achse (°)", rotationApply: "Vorkommen drehen",
    rotationUnavailable: "Die Ausrichtung dieser Platzierung kann nicht bearbeitet werden.",
    windowFill: "Fenster in Öffnung einsetzen", windowApply: "Fenster erstellen", windowName: "Fenstername", windowDepth: "Glasdicke (m)",
    fillKind: "Einbauteil", fillDoor: "Tür", fillWindow: "Fenster",
    doorFill: "Tür in Öffnung einsetzen", doorApply: "Tür erstellen", doorName: "Türname", doorDepth: "Türblattdicke (m)",
    doorThickness: "Die Paneeldicke muss positiv sein und darf die Öffnungstiefe nicht überschreiten.",
    openingStale: "Die Auswahl hat sich während der Vorbereitung geändert. Prüfen Sie die Öffnung erneut.",
    slabRemoveConfirm: "Ich möchte diese Deckenöffnung entfernen.", slabRemoveApply: "Deckenöffnung entfernen",
    slabRemoveUnavailable: "Diese Öffnung kann nicht entfernt werden, ohne andere IFC-Daten zu verändern.",
    slabOpeningInspect: "Deckenöffnung prüfen", slabOpeningUnsupported: "Die Geometrie dieser Deckenöffnung wird nicht unterstützt oder ist nicht eindeutig.",
    slabOpeningsTitle: "Deckenöffnungen", slabOpeningGo: "Öffnung prüfen", slabHostGo: "Decke auswählen", slabPrevious: "Vorherige Öffnungen", slabNext: "Weitere Öffnungen",
    slabHost: "Decke", slabRelation: "Öffnungsbeziehung", slabProfile: "Profil", slabType: "Öffnungstyp",
    slabCutTitle: "Deckenöffnung ausschneiden", slabCutApply: "Deckenöffnung erstellen",
    slabCutMode: "Ausschnittart", slabCutThrough: "Durchgehende Öffnung", slabCutRecess: "Vertiefung von oben", slabCutDepth: "Vertiefungstiefe (m)", slabCutDepthInvalid: "Geben Sie eine positive Vertiefungstiefe kleiner als die Deckendicke ein.",
    slabCutX: "Mitte X (m)", slabCutY: "Mitte Y (m)", slabCutLength: "Öffnungsgrösse X (m)", slabCutWidth: "Öffnungsgrösse Y (m)",
    slabCutUnavailable: "Der Deckenkörper oder eine vorhandene Öffnung liegt ausserhalb des unterstützten rechteckigen Bereichs.",
    slabCutOutside: "Platzieren Sie die Öffnung innerhalb der Decke.", slabCutInvalid: "Geben Sie endliche Mittelpunktskoordinaten und positive Öffnungsabmessungen ein.",
    slabCutOverlap: "Halten Sie Abstand zu den vorhandenen Deckenöffnungen.",
    slabCutStale: "Die Decke wurde geändert. Öffnen Sie das Formular erneut, um die aktuellen Abmessungen zu lesen.",
    slabCircle: "Kreisförmig", slabRectangle: "Rechteckig", slabRecess: "Aussparung", slabOpening: "Öffnung", slabUnspecified: "Nicht angegeben",
    slabPlacement: "Platzierung", slabIndependent: "Unabhängig platziert", slabHostRelative: "Relativ zur Decke",
    slabRadius: "Radius (m)", slabProfileX: "Profil X (m)", slabHeight: "Profil Y (m)", slabDepth: "Extrusionstiefe (m)",
    fillingDepthEdit: "Paneeldicke bearbeiten", fillingDepthApply: "Paneeldicke übernehmen", fillingDepthOpening: "Öffnung",
    fillingDepthUnavailable: "Für dieses Einbauteil ist kein unterstütztes, eindeutig zugeordnetes Paneel verfügbar.",
    fillingDepthStale: "Das Einbauteil wurde geändert. Öffnen Sie das Formular erneut, um die aktuelle Dicke zu lesen.",
    doorUnavailable: "Für ein Einbauteil muss die Öffnung zu einer unterstützten Wand in genau einem Geschoss gehören.",
    filledOpeningMove: "Gefüllte Öffnung verschieben", filledOpeningApply: "Öffnung und Einbauteil verschieben",
    includedFilling: "wird mit der Öffnung verschoben",
    openingEdit: "Öffnung bearbeiten", openingEditApply: "Änderung der Öffnung übernehmen", openingEditHost: "Zugehörige Wand",
    openingEditUnsupported: "Diese Öffnung kann nicht sicher verschoben oder in ihrer Größe geändert werden.", openingEditRetry: "Öffnen Sie diesen Bereich erneut, um die Öffnung zu prüfen.",
    openingCreate: "Öffnung erstellen", openingX: "Wand-X (m)", openingY: "Wand-Y (m)", openingZ: "Unterkante (m)",
    openingLength: "Öffnungsbreite (m)", openingThickness: "Schnitttiefe (m)", openingHeight: "Öffnungshöhe (m)",
    openingInvalid: "Geben Sie endliche Koordinaten und positive Öffnungsmaße ein.",
    openingOutside: "Platzieren Sie die Öffnung innerhalb der Wand. Der Schnitt muss beide Wandflächen durchdringen.",
    openingUnsupported: "Für eine Öffnung sind eine unterstützte rechteckige Wand und überprüfbare bestehende Schnitte erforderlich.",
    openingOverlap: "Öffnungen dürfen sich weder überlappen noch berühren.",
    openingLimit: "Der Editor unterstützt bis zu 255 Öffnungen pro Wand.",
    openingUnits: "Die Abmessungen lassen sich nicht in der Längeneinheit des Modells darstellen.",
    openingPreview: "Die Wandöffnung konnte nicht dargestellt werden",
    duplicateSlab: "Decke duplizieren", slabDuplicateUnavailable: "Diese Decke kann mit ihrer aktuellen Geometrie oder ihren Beziehungen nicht sicher dupliziert werden.", slabDuplicateStale: "Das Dokument oder die Auswahl wurde geändert. Prüfen Sie die Decke und versuchen Sie es erneut.", slabSectionUnrepresentable: "Die geänderte Decke kann nicht sicher dargestellt werden.", slabDimensionsUnavailable: "Diese Deckenabmessungen können nicht sicher bearbeitet werden.", wallDimensionsUnavailable: "Diese Wandabmessungen können nicht sicher bearbeitet werden.", wallSectionUnrepresentable: "Die geänderte Wand kann nicht sicher dargestellt werden.", duplicateColumn: "Stütze duplizieren", columnDuplicateUnavailable: "Diese Stütze kann mit ihrer aktuellen Geometrie oder ihren Beziehungen nicht sicher dupliziert werden.", columnDuplicateStale: "Das Dokument oder die Auswahl wurde geändert. Prüfen Sie die Stütze und versuchen Sie es erneut.", duplicateWall: "Wand duplizieren", duplicateBeam: "Träger duplizieren", beamDuplicateUnavailable: "Dieser Träger kann mit seiner aktuellen Geometrie oder seinen Beziehungen nicht sicher dupliziert werden.", duplicateX: "X-Versatz zur übergeordneten Platzierung (Modelleinheiten)",
    duplicateY: "Y-Versatz zur übergeordneten Platzierung (Modelleinheiten)",
    duplicatePlacement: "Zum Duplizieren braucht die Wand eine einzeln bearbeitbare Platzierung.",
    duplicateAssociation: "Die Wand hat Beziehungen außerhalb des unterstützten Kopierumfangs.",
    duplicateRepresentation: "Zum Duplizieren braucht die Wand eine unterstützte direkte Extrusion.",
    duplicateContainment: "Zum Duplizieren braucht die Wand genau einen räumlichen Container.",
    deleteOccurrence: "Instanz löschen", confirmDeletion: "Ausgewählte Instanz löschen? Sie können diese Änderung rückgängig machen.",
    deleteBlocked: "Diese Instanz hat eine Beziehung, die der Editor nicht sicher entfernen kann.",
    refineOpenings: "Öffnungen genauer anzeigen", refiningOpenings: "Vorschau der Öffnungen wird verfeinert",
    spatialOpen: "Modellhierarchie durchsuchen", spatialTitle: "Modellhierarchie", spatialUp: "Zur übergeordneten Ebene",
    spatialChildren: "Inhalt anzeigen", spatialPrevious: "Vorherige Einträge", spatialNext: "Nächste Einträge",
    spatialPreparing: "Modellhierarchie wird gelesen", spatialEmpty: "Keine Modelleinträge",
    prismStorey: "Zielgeschoss", prismChooseStorey: "Geschoss auswählen",
    prismTitle: "Element erstellen", prismKind: "Elementtyp", prismWall: "Wand", prismSlab: "Platte", prismColumn: "Stütze", prismRoundColumn: "Runde Stütze", prismRadius: "Radius (m)", roundColumnStale: "Das Dokument oder Zielgeschoss wurde geändert. Prüfen Sie die Stütze und versuchen Sie es erneut.", prismBeam: "Träger", beamCreate: "Träger erstellen", beamDefault: "Neuer Träger", beamWidth: "Querschnittsbreite (m)", beamHeight: "Querschnittshöhe (m)", beamX: "Mitte X (m)", beamY: "Mitte Y (m)", beamNote: "Der Träger verläuft entlang der Geschoss-X-Achse; seine Unterseite liegt auf Geschosshöhe.", beamStale: "Das Dokument oder Zielgeschoss wurde geändert. Prüfen Sie den Träger und versuchen Sie es erneut.",
    wallCreate: "Wand erstellen", wallDefault: "Neue Wand", slabCreate: "Platte erstellen", slabDefault: "Neue Platte",
    columnCreate: "Stütze erstellen", columnDefault: "Neue Stütze", prismName: "Elementname",
    wallLength: "Länge (m)", wallThickness: "Dicke (m)", wallHeight: "Höhe (m)",
    slabWidth: "Breite (m)", slabThickness: "Plattendicke (m)", columnWidth: "Querschnittsbreite (m)", columnDepth: "Querschnittstiefe (m)",
    wallX: "Geschoss-X (m)", wallY: "Geschoss-Y (m)",
    projectDefault: "Projekt", siteDefault: "Grundstück", buildingDefault: "Gebäude", storeyDefault: "Geschoss",
    draftPreviousDocuments: "Vorherige Dokumente", draftPreviousRevisions: "Neuere Revisionen", draftReplaceAccept: "Geöffnetes Modell ersetzen", draftReplaceCancel: "Geöffnetes Modell behalten", draftBrowsing: "Lokale Entwürfe werden geladen", draftCopy: "Als separate lokale Kopie speichern", draftChooser: "Lokaler Entwurfsverlauf", draftDocuments: "Dokumente", draftRevisions: "Revisionen", draftNextDocuments: "Nächste Dokumente", draftNextRevisions: "Ältere Revisionen", draftOpen: "Gewählte Revision öffnen", draftClose: "Schließen", draftEmpty: "Keine lokalen Entwürfe", draftSelect: "Dokument und Revision auswählen", draftLoading: "Lokale Entwürfe werden geladen", draftConflict: "Der Entwurf wurde in einem anderen Tab geändert. Deine Änderungen bleiben geöffnet; öffne den Verlauf erneut oder speichere eine separate Kopie.", draftReplacementLimit: "Die Eingabe ist zu groß, um das Modell sicher zu ersetzen; kürzen oder übernehmen Sie sie zuerst.", draftReplace: "Das geöffnete Modell ersetzen? Ungespeicherte Änderungen gehen verloren.", draftOrigin: "Wiederhergestellte Revision", draftPending: "Speichern erstellt eine neue Revision",
    draftSave: "Entwurf lokal speichern", draftResume: "Lokalen Entwurf wiederherstellen", draftSaving: "Lokaler Entwurf wird gespeichert",
    draftSaved: "Lokaler Entwurf gespeichert", draftRestored: "Lokaler Entwurf wiederhergestellt", draftMissing: "Kein lokaler Entwurf gespeichert",
    openingDraftLimit: "Die Eingabe ist für das Erstellen der Öffnung zu groß; kürzen oder übernehmen Sie sie zuerst.", openingDraftStale: "Die Öffnungsanforderung ist nicht mehr aktuell.", historyDraftLimit: "Die Eingabe ist für Rückgängig oder Wiederholen zu groß; kürzen oder übernehmen Sie sie zuerst.", historyStale: "Die Verlaufsanforderung ist nicht mehr aktuell.", findingInspect: "Untersuchen", propertyDirty: "Nicht übernommene Eigenschaftseingabe verwerfen und die Eigenschaft wechseln?", propertyDraftLimit: "Die Eingabe ist zu groß für den Eigenschaftswechsel; kürzen oder übernehmen Sie sie zuerst.", fieldDirty: "Nicht übernommenen Text verwerfen und das Feld wechseln?", fieldDraftLimit: "Die Eingabe ist zu groß für den Feldwechsel; kürzen oder übernehmen Sie sie zuerst.", findingDirty: "Nicht übernommene Eingaben verwerfen und ein anderes Element untersuchen?", findingKeep: "Weiter bearbeiten", findingDiscard: "Eingaben verwerfen", findingDraftLimit: "Die Eingabe ist zu groß, um ein anderes Element zu untersuchen; kürzen oder übernehmen Sie sie zuerst.", findingStale: "Die Diagnose ist nicht mehr aktuell.", findingTitle: "Diagnosen", findingSweptPreview: "Die Vorschau zeigt die gekrümmte Sweep-Fläche als Näherung.", findingOpenSpace: "Eine offene Polylinie des Raumprofils verhindert die Vorschau dieser Geometrie.", findingCompositeSample: "Ein gekrümmtes Profil wird als angenäherte Oberflächenvorschau angezeigt.", findingAdvancedSelf: "Eine B-Spline-Begrenzung ist als selbstschneidend angegeben; ihre Form wurde nicht geprüft.", findingAdvanced2d: "Eine B-Spline-Begrenzung verwendet 2D-Kontrollpunkte mit 3D-Kantenpunkten; eine geprüfte Zuordnung ist erforderlich.", findingAdvancedPolyline: "Eine Begrenzungspolylinie verwendet 2D-Punkte mit 3D-Kantenpunkten. Für die Vorschau ist eine geprüfte Zuordnung erforderlich.", findingWarning: "Warnung", findingError: "Fehler", findingProfileRecovery: "Die Vorschau verwendet den einzigen geschlossenen Verlauf bei widersprüchlicher Trimm- und Segmentrichtung.", findingLinearFallback: "Die Vorschau verwendet die angegebene kartesische Ersatzplatzierung; sie wurde nicht unabhängig geprüft.",
    findingPrevious: "Vorherige Diagnosen", findingNext: "Nächste Diagnosen",
    frame: "Vorschau wird gezeichnet", frameStop: "Zeichnen abbrechen",
    diagnostics: "Diagnosen", error: "IFC-Vorgang fehlgeschlagen", encoding: "Die IFC-Datei enthält ungültiges UTF-8", editionMalformed: "Der IFC-Header ist fehlerhaft", editionLimit: "Der IFC-Header überschreitet das Verarbeitungslimit", editionUnsupported: "Das IFC-Schema wird nicht unterstützt oder ist mehrdeutig", editionDetect: "IFC-Header wird gelesen", editionHeader: "IFC-Header wird geprüft",
    archive: "IFCZIP konnte nicht geöffnet werden", archiveWrite: "IFCZIP konnte nicht geschrieben werden",
    left: "Nach links drehen", right: "Nach rechts drehen", up: "Nach oben drehen", down: "Nach unten drehen", plus: "Vergrößern", minus: "Verkleinern",
    pan: "Verschieben", fit: "Ansicht einpassen", focusSelection: "Auswahl einpassen",
    section: "Schnittansicht", sectionEnabled: "Schnitt aktivieren", sectionAxis: "Schnittachse", sectionSide: "Seite beibehalten", sectionPositive: "Positiv", sectionNegative: "Negativ", sectionOffset: "Schnittposition (m)", sectionError: "Schnitt konnte nicht angezeigt werden", previewFrameError: "Vorschau konnte nicht gezeichnet werden. Mit Ansicht einpassen erneut versuchen.",
    directrixPreview: "Geführte Mittellinie wird vorbereitet", directrixToggle: "Gewählte geführte Mittellinie anzeigen", directrixInfo: "Zeigt die Quellmittellinie des gewählten Stabs durch Oberflächen; sie ist keine bearbeitbare Geometrie. In Schnitt- und Typansichten nicht verfügbar.", directrixUnavailable: "Die gewählte Mittellinie kann nicht angezeigt werden.", directrixStale: "Modell oder Auswahl wurde geändert; erneut versuchen.", referenceAxes: "Referenzachsen anzeigen", axisUnsupported: "Einige Referenzachsen werden nicht unterstützt.", axisEmpty: "Dieses Modell enthält keine Referenzachsen.", axisLimit: "Zu viele Referenzachsen für die Anzeige.", axisStale: "Das Modell wurde geändert; versuchen Sie es erneut.", axisFailed: "Referenzachsen konnten nicht angezeigt werden.", referenceAxesInfo: "Gestrichelte Referenzachsen sind durch Oberflächen sichtbar. Klicken Sie auf eine freiliegende Rasterlinie, um das Raster auszuwählen. In Schnitt- und Typansichten nicht verfügbar.",
    inspectorWidth: "Inspektorbreite",
    wireframe: "Drahtmodell",
    surfaceEdges: "Oberflächenkanten",
    direction: "Ansichtsrichtung", orbit: "Freie Ansicht", top: "Oben (XY)", bottom: "Unten (XY)", front: "Vorne (XZ)", back: "Hinten (XZ)", side: "Rechts (YZ)", leftSide: "Links (YZ)",
    isolate: "Auswahl isolieren", showAll: "Gesamtes Modell anzeigen", isolating: "IFC-Geometrie wird isoliert", isolated: "Isoliert",
    hideSelection: "Auswahl ausblenden", showSelection: "Auswahl einblenden", showHidden: "Ausgeblendete Objekte anzeigen",
    changingVisibility: "Sichtbare Objekte werden aktualisiert", hiddenObjects: "ausgeblendet",
    emptyIsolation: "Diese Auswahl enthält keine sichtbare Geometrie.",
    measure: "Abstand messen", measureCenter: "Ansichtsmitte verwenden", measureClear: "Messung löschen", measureSnap: "An sichtbare Eckpunkte fangen (gefüllt, Flächenkanten aus)", measureSnapFallback: "Letzter Punkt: freier Flächenpunkt (kein geprüfter Eckpunkt)", measureVertexSnapped:"Letzter Punkt: ursprünglicher Netzeckpunkt", measureVertexPrevious:"Vorheriger sichtbarer Eckpunkt", measureVertexNext:"Nächster sichtbarer Eckpunkt", measureVertexUse:"Sichtbaren Eckpunkt verwenden", measureVertexReady:"Sichtbarer Eckpunkt", measureVertexHint:"Eingabetaste zum Übernehmen", measureVertexLoading:"Sichtbare Eckpunkte werden geprüft", measureVertexLimited:"Zu viele Eckpunkte für eine sichere Prüfung", measureVertexNone:"Kein geprüfter sichtbarer Eckpunkt",
    measureKeyboard: "Bei aktiviertem Fangen wählt V den nächsten sichtbaren Eckpunkt und Umschalt+V den vorherigen. Umschalt- und Pfeiltasten verschieben die Ansicht. Die Eingabetaste übernimmt den Eckpunkt oder die Ansichtsmitte. Escape beendet die Messung.",
    gridInspect:"Rasterachsen untersuchen", gridAxis:"Rasterachse", gridTag:"Achsenbezeichnung", gridApply:"Achsenbezeichnung übernehmen", gridUnset:"Achsenbezeichnung entfernen", gridReset:"Entwurf zurücksetzen", gridPrevious:"Vorherige Rasterachsen", gridNext:"Weitere Rasterachsen", gridConflict:"Die Achse hat sich geändert. Setzen Sie den Entwurf zurück.", gridRefresh:"Untersuchen Sie das Raster nach der Modelländerung erneut.", gridEmpty:"Dieses Raster hat keine unterstützten Achsenbezeichnungen.", gridShared:"Diese Achse wird gemeinsam genutzt und kann nur untersucht werden.", gridInvalid:"Die Achsenbezeichnung ist ungültig oder zu lang.", gridStale:"Die Rasterachse hat sich geändert. Untersuchen Sie sie erneut.",
    measureTarget:"Messziel", measureSurface:"Oberfläche", measureReferenceGrid:"Referenzraster",
    measureGrid:"Wählen Sie zwei Punkte auf sichtbaren Rasterlinien. Nahe Endpunkte rasten ein.", measureGridMiss:"An diesem Punkt ist keine Rasterlinie sichtbar.",
    measureFirst: "Ersten Punkt wählen", measureSecond: "Zweiten Punkt wählen",
    measureUnverified: "Für Abstandsmessungen sind bestätigte Projektlängeneinheiten und ein gemeinsamer Geometriekontext erforderlich.",
    measureMiss: "Keine Oberfläche an diesem Punkt", measureRange: "Abstand außerhalb des unterstützten Bereichs",
    dropFile: "IFC-Datei ablegen", dropSingle: "Eine IFC-Datei ablegen",
    inspectProperties: "Eigenschaften prüfen", inspectingProperties: "IFC-Eigenschaften werden gelesen", inspectingMaterials: "IFC-Materialzuordnungen werden gelesen",
    materialAssignmentUnavailable: "Diese Instanz hat bereits eine Materialzuordnung oder ihre Materialbeziehungen sind nicht eindeutig.",
    materialSelectionUnavailable: "Das ausgewählte IFC-Material ist nicht verfügbar.",
    property: "Eigenschaft", propertyValue: "Eigenschaftswert", propertyApply: "Eigenschaftswert übernehmen",
    propertyTrue: "Wahr", propertyFalse: "Falsch", propertyUnknown: "Unbekannt",
    propertyEmpty: "Keine unterstützten Eigenschaften oder Mengen", propertyShared: "Gemeinsam genutzte Eigenschaft", propertyTypeOrigin: "Typ", propertyTypeOpen: "Typ öffnen",
    quantityFormula: "Mengenformel", quantityRange: "Geben Sie eine Menge von null oder größer ein.",
    propertyPrevious: "Vorherige Eigenschaften", propertyNext: "Nächste Eigenschaften",
    propertyCreate: "Eigene Eigenschaft hinzufügen", propertySet: "Eigenschaftssatz", propertyName: "Name der Eigenschaft", propertyType: "Eigenschaftstyp",
    propertyTypeChoice: "Typ wählen", propertyTypeText: "Text", propertyTypeInteger: "Ganzzahl", propertyTypeReal: "Dezimalzahl",
    propertyTypeIdentifier: "Kennung", propertyTypeMultiline: "Mehrzeiliger Text",
    propertyTypeBoolean: "Wahrheitswert", propertyTypeLogical: "Logisch (drei Werte)", propertyDuplicate: "In diesem Satz gibt es bereits eine Eigenschaft mit diesem Namen.",
    propertySetUnavailable: "Dieser Eigenschaftssatz wird gemeinsam genutzt, geerbt oder ist nicht eindeutig.",
    propertySetReserved: "Wähle einen Namen ohne das reservierte Präfix Pset_ oder Qto_.",
  },
};

type Locale = keyof typeof labels;
type Label = keyof (typeof labels)["en"];
const propertyInputErrors: ReadonlyMap<string, {en: string; de: string}> = new Map([
  ["ifc.wall-depth.unsupported",{en:"This wall needs one private rectangular body and a separate axis for depth editing.",de:"Für die Tiefenbearbeitung braucht diese Wand einen eindeutig zugeordneten Rechteckkörper und eine separate Achse."}],
  ["ifc.wall-depth.value",{en:"Enter a positive finite depth in the displayed project unit.",de:"Geben Sie eine positive endliche Tiefe in der angezeigten Projekteinheit ein."}],
  ["ifc.wall-depth.stale",{en:"The wall changed. Read its depth again before applying the edit.",de:"Die Wand hat sich geändert. Lesen Sie ihre Tiefe erneut ab, bevor Sie die Änderung übernehmen."}],
  ["ifc.wall-depth.capacity",{en:"This session has reached its limit of 32 wall depth edits. Export and reopen the IFC to continue.",de:"Diese Sitzung hat die Grenze von 32 Wandtiefenänderungen erreicht. Exportieren und öffnen Sie die IFC-Datei erneut."}],
  ["ifc.depth.value",{en:"Enter a positive finite depth in the displayed project unit.",de:"Geben Sie eine positive endliche Tiefe in der angezeigten Projekteinheit ein."}],
  ["ifc.depth.unsupported",{en:"This column's body cannot be edited as a simple exclusive rectangular extrusion.",de:"Der Körper dieser Stütze kann nicht als einfache, eindeutig zugeordnete Rechteckextrusion bearbeitet werden."}],
  ["ifc.measure.unit",{en:"This column does not have a supported project length unit.",de:"Diese Stütze hat keine unterstützte Projektlängeneinheit."}],
  ["ifc.depth.scene-owner",{en:"Load this column's body before editing its depth.",de:"Laden Sie den Körper dieser Stütze vor dem Bearbeiten der Tiefe."}],
  ["property.identifier-width", {en: "Use at most 255 characters for an IFC identifier.", de: "Geben Sie höchstens 255 Zeichen für eine IFC-Kennung ein."}],
  ["property.text-unicode", {en: "The value contains an invalid Unicode character.", de: "Der Wert enthält ein ungültiges Unicode-Zeichen."}],
  ["property.numeric-length", {en: "Use at most 128 characters for a numeric property.", de: "Geben Sie höchstens 128 Zeichen für eine numerische Eigenschaft ein."}],
  ["property.integer", {en: "Enter a whole number.", de: "Geben Sie eine Ganzzahl ein."}],
  ["property.integer-range", {en: "The integer is outside the signed 64-bit range.", de: "Die Ganzzahl liegt außerhalb des 64-Bit-Bereichs."}],
  ["property.real", {en: "Enter a valid decimal number.", de: "Geben Sie eine gültige Dezimalzahl ein."}],
  ["property.real-range", {en: "The number is too large for a finite IFC value.", de: "Die Zahl ist zu groß für einen endlichen IFC-Wert."}],
  ["property.real-underflow", {en: "The number is too close to zero to store.", de: "Die Zahl liegt zu nah an null, um sie zu speichern."}],
  ["property.positive-length", {en: "The length must be greater than zero.", de: "Die Länge muss größer als null sein."}],
  ["property.positive-angle", {en: "The angle must be greater than zero.", de: "Der Winkel muss größer als null sein."}],
  ["property.positive-ratio", {en: "The ratio must be greater than zero.", de: "Das Verhältnis muss größer als null sein."}],
  ["property.normalized-ratio", {en: "The ratio must be between zero and one.", de: "Das Verhältnis muss zwischen null und eins liegen."}],
]);

const ifcZipGerman: Record<IfcZipReason, string> = {
  "filename_invalid": "Der Dateiname ist ungültig.",
  "filename_bom": "Der Dateiname beginnt mit U+FEFF.",
  "record_boundary": "Die Datensatzgrenze ist ungültig.",
  "extra_incomplete": "Ein Zusatzfeld ist unvollständig.",
  "extra_unsupported": "ZIP64 oder zusätzliche Daten werden nicht unterstützt.",
  "unicode_ambiguous": "Der Unicode-Pfad ist mehrdeutig oder unvollständig.",
  "root_required": "Das Archiv muss eine IFC-Datei im Hauptverzeichnis enthalten.",
  "footer_ambiguous": "Das Verzeichnisende ist mehrdeutig.",
  "single_model": "Das Archiv muss ein Modell auf einem Datenträger enthalten.",
  "directory_boundary": "Die Verzeichnisgrenze ist ungültig.",
  "root_member": "Das Archiv muss eine reguläre Datei im Hauptverzeichnis enthalten.",
  "regular_file": "Das Archiv enthält keine reguläre Datei.",
  "compression_flags": "Die Komprimierung oder die Kennzeichen werden nicht unterstützt.",
  "member_directory": "Der Dateieintrag im Verzeichnis ist ungültig.",
  "size_limit": "Das Modell überschreitet die zulässige Größe.",
  "headers_mismatch": "Lokaler Header und Verzeichniseintrag stimmen nicht überein.",
  "member_overlap": "Die Datei überschneidet das Verzeichnis.",
  "names_mismatch": "Die Dateinamen im lokalen Header und im Verzeichnis stimmen nicht überein.",
  "unicode_mismatch": "Die Unicode-Pfade im lokalen Header und im Verzeichnis stimmen nicht überein.",
  "metadata_mismatch": "Die lokalen Größen oder die Prüfsumme stimmen nicht überein.",
  "descriptor_invalid": "Der Datenbeschreiber ist ungültig.",
  "descriptor_mismatch": "Der Datenbeschreiber stimmt nicht mit dem Verzeichnis überein.",
  "unexpected_trailer": "Vor dem Verzeichnis stehen unerwartete Daten.",
  "declared_size": "Das Modell überschreitet seine angegebene Größe.",
  "payload_mismatch": "Die Modellgröße oder Prüfsumme stimmt nicht überein.",
  "output_name": "Ein IFC-Dateiname im Hauptverzeichnis ist erforderlich.",
  "source_size": "Die Größe der Quelldaten hat sich geändert.",
  "unexpected": "Das Archiv konnte nicht verarbeitet werden."
};
type OperationKind = "directrixPreview" | "opening" | "previewing" | "isolating" | "changingVisibility" | "inspecting" | "inspectingProperties" | "inspectingMaterials" | "spatialPreparing" | "refiningOpenings" | "applying" | "saving" | "savingPreview" | "undoing" | "redoing" | "draftSaving" | "draftBrowsing";
type OperationControl = IfcIoControl & { signal: AbortSignal };
type TextField = "name" | "description" | "objectType" | "tag" | "longName";
type TextSlot = { index: number; domain?: IfcTypeExpression; editable?: boolean; optional: boolean; value: string | undefined };
type EntitySlot = { id: bigint; globalId?: string; typeName: string; fields: Map<TextField, TextSlot>; typeProduct: boolean; materialType?: boolean; materialOccurrence?: boolean; columnDepthSimple?: boolean };
type ModelSource =
  | ({ edition: "IFC4X3_ADD2" } & ({ snapshot: IfcSnapshot; history?: never } | { snapshot?: never; history: IfcEditHistory }))
  | { edition: EarlierIfcEdition; session: EditionSession; filename: string; metresPerUnit?: number; declaredSiLength?: Extract<DepthLengthUnit,{kind:"si"}>; history?: never };
type Preview = { meshes: IfcTriangleMesh[]; center: Point; radius: number; work: number; bounds: MeshBounds; meshBounds: ReadonlyMap<IfcTriangleMesh, MeshBounds>; productBounds: ReadonlyMap<string, MeshBounds>; findings: IfcExchangeDiagnostic[]; limited?: boolean; textures?: ReadonlyMap<IfcTriangleMesh, ViewTexture>; texture?: PreviewTextures };
type ModelVisibility = { hidden: ReadonlySet<string>; view: Preview };
type Model = {
  source: ModelSource; placed: Preview; typePreview?: { id: string; view: Preview; placedCamera: Camera; placedSection: SectionSettings };
  isolation?: { id: string; view: Preview; camera: Camera; placedSection: SectionSettings };
  visibility?: ModelVisibility;
  entities: Map<string, EntitySlot>; entityOrder: string[]; entitiesByGlobalId: ReadonlyMap<string, string | string[]>; hasTextureMaps: boolean; hasGrid:boolean; fileName?: IfcValue[]; prismStoreys?: readonly PrismStorey[];
  openingHosts?: ReadonlyMap<string, string | null>;
  slabOpenings?: ReadonlyMap<string, readonly string[]>;
  productMeshes: Map<string, IfcTriangleMesh | null>; extrusionByProduct: Map<string, ExtrusionDepth | null>; extrusionByItem: Map<bigint, ExtrusionDepth>;
  diskByProduct: Map<string, IfcDiskRadiusEdit | null>; diskByItem: Map<bigint, IfcDiskRadiusEdit>;
  stationByProduct: Map<string, IfcSectionStationEdit | null>; stationByPoint: Map<bigint, IfcSectionStationEdit>;
  placementByProduct: Map<string, LocalPlacement | null>; placementByPoint: Map<bigint, LocalPlacement>;
  propertiesByProduct: Map<string, ScalarProperty[]>; propertyById: Map<bigint, ScalarProperty>;
  spatial?: SpatialIndex;
  openingWork?: number;
  original: Blob; filename: string; binding: DraftBinding;
};
type DraftBinding = { documentId: string; expectedHead: number | null; loadedRevision: number | null };
type OpenInput = { text?: string; original?: Blob; filename?: string; draft?: StoredIfcDraft; binding?: DraftBinding; recovery?: true };
type DraftStatus = "draftSaved" | "draftRestored" | "draftMissing" | "draftConflict";
const textFields = new Map<string, TextField>([["NAME", "name"], ["DESCRIPTION", "description"], ["OBJECTTYPE", "objectType"], ["TAG", "tag"], ["LONGNAME", "longName"]]);
const entityPageSize = 256;


function element<T extends HTMLElement>(id: string): T {
  const found = document.getElementById(id);
  if (!found) throw new Error("Missing IFC editor control #" + id);
  return found as T;
}

const language = element<HTMLSelectElement>("language");
const workspace = element("workspace");
const inspectorWidth = element<HTMLInputElement>("inspector-width");
const sample = element<HTMLButtonElement>("sample");
const newEdition = element<HTMLSelectElement>("new-edition");
const newDocument = element<HTMLButtonElement>("new-document");
const file = element<HTMLInputElement>("file");
const save = element<HTMLButtonElement>("export");
const saveZip = element<HTMLButtonElement>("export-zip");
const downloadPreview = element<HTMLButtonElement>("download-preview");
const apply = element<HTMLButtonElement>("apply");
const unset = element<HTMLButtonElement>("unset");
const cancel = element<HTMLButtonElement>("cancel");
const undo = element<HTMLButtonElement>("undo");
const redo = element<HTMLButtonElement>("redo");
const typePreviewButton = element<HTMLButtonElement>("type-preview");
const frameControls = element("frame-controls");
const frameProgress = element<HTMLProgressElement>("frame-progress");
const frameStop = element<HTMLButtonElement>("frame-stop");
const previewFrameError = element("preview-frame-error");
const metadata = element<HTMLDetailsElement>("metadata");
const documentName = element<HTMLInputElement>("document-name");
const documentApply = element<HTMLButtonElement>("document-apply");
const inspectGeometry = element<HTMLButtonElement>("inspect-geometry");
const geometryGroup = element("geometry-edit");
const geometryResult = element("geometry-result");
const extrusionForm = element<HTMLFormElement>("extrusion-form");
const extrusionDepth = element<HTMLInputElement>("extrusion-depth");
const beamSectionFields = element("beam-section-fields");
const beamSectionWidth = element<HTMLInputElement>("beam-section-width");
const beamSectionHeight = element<HTMLInputElement>("beam-section-height");
const roundRadius = element<HTMLInputElement>("round-radius");
const extrusionApply = element<HTMLButtonElement>("extrusion-apply");
const stationForm=element<HTMLFormElement>("station-form"),stationStart=element<HTMLInputElement>("station-start"),stationEnd=element<HTMLInputElement>("station-end"),stationApply=element<HTMLButtonElement>("station-apply");
const diskForm=element<HTMLFormElement>("disk-radius-form"),diskRadius=element<HTMLInputElement>("disk-radius"),diskApply=element<HTMLButtonElement>("disk-radius-apply");
const placementForm = element<HTMLFormElement>("placement-form");
const placementResult = element("placement-result");
const placementInput = ["x", "y", "z"].map(axis => element<HTMLInputElement>("placement-" + axis));
const placementApply = element<HTMLButtonElement>("placement-apply");
const rotationForm = element<HTMLFormElement>("rotation-form");
const rotationDegrees = element<HTMLInputElement>("rotation-degrees");
const rotationApply = element<HTMLButtonElement>("rotation-apply");
const openingAuthoring = element<HTMLDetailsElement>("opening-authoring");
const openingForm = element<HTMLFormElement>("opening-form");
const openingFields = element<HTMLFieldSetElement>("opening-fields");
const openingX = element<HTMLInputElement>("opening-x");
const openingY = element<HTMLInputElement>("opening-y");
const openingZ = element<HTMLInputElement>("opening-z");
const openingLength = element<HTMLInputElement>("opening-length");
const openingThickness = element<HTMLInputElement>("opening-thickness");
const openingHeight = element<HTMLInputElement>("opening-height");
const openingTitle = element("opening-title");
const openingApply = element("opening-apply");
const openingNote = element("opening-note");
const openingFilling = element<HTMLDetailsElement>("opening-filling");
const openingFillingForm = element<HTMLFormElement>("opening-filling-form");
const openingFillingFields = element<HTMLFieldSetElement>("opening-filling-fields");
const openingFillingDoor = element<HTMLInputElement>("opening-filling-door");
const openingFillingWindow = element<HTMLInputElement>("opening-filling-window");
const openingFillingName = element<HTMLInputElement>("opening-filling-name");
const openingFillingThickness = element<HTMLInputElement>("opening-filling-thickness");
type OpeningInspection = NonNullable<ReturnType<typeof inspectIfc4x3MovableOpeningSteps> extends Generator<unknown, infer Result, unknown> ? Result : never>;
let openingOwner: string | undefined;
let openingMode: "create" | "edit" | "slab" | undefined;
let openingRevision: number | undefined;
let openingRead: OpeningInspection | null | undefined;
const slabOpeningPreview = element("slab-opening-preview");
const slabRemoveForm = element<HTMLFormElement>("slab-remove-form");
const slabRemoveConfirm = element<HTMLInputElement>("slab-remove-confirm");
const slabRemoveButton = element<HTMLButtonElement>("slab-remove-apply");
const slabCut = element<HTMLDetailsElement>("slab-cut-authoring");
const slabCutTitle = element("slab-cut-title");
const slabCutNote = element("slab-cut-note");
const slabCutForm = element<HTMLFormElement>("slab-cut-form");
const slabCutFields = element<HTMLFieldSetElement>("slab-cut-fields");
const slabCutX = element<HTMLInputElement>("slab-cut-x");
const slabCutY = element<HTMLInputElement>("slab-cut-y");
const slabCutLength = element<HTMLInputElement>("slab-cut-length");
const slabCutWidth = element<HTMLInputElement>("slab-cut-width");
const slabCutMode = element<HTMLFieldSetElement>("slab-cut-mode");
const slabCutRecess = element<HTMLInputElement>("slab-cut-recess");
const slabCutDepth = element<HTMLInputElement>("slab-cut-depth");
const slabCutDepthField = element("slab-cut-depth-field");
type SlabCutTarget = NonNullable<Awaited<ReturnType<typeof inspectIfc4x3RectangularSlabCutTarget>>>;
let slabCutOwner: string | undefined;
let slabCutRevision: number | undefined;
let slabCutRead: SlabCutTarget | null | undefined;
const slabNavigation = element("slab-opening-navigation");
const slabNavigationTitle = element("slab-opening-navigation-title");
const slabNavigationRows = element<HTMLOListElement>("slab-opening-navigation-rows");
const slabNavigationPrevious = element<HTMLButtonElement>("slab-opening-navigation-previous");
const slabNavigationNext = element<HTMLButtonElement>("slab-opening-navigation-next");
const slabNavigationPage = element("slab-opening-navigation-page");
const slabNavigationSize = 32;
let slabNavigationOwner = "", slabNavigationOffset = 0;
let slabNavigationCache: { index: Model["slabOpenings"]; owner: string; locale: Locale; offset: number; disabled: boolean } | undefined;
let slabOpeningRead: SlabOpeningInspection | null | undefined;
let shownSlabOpening: SlabOpeningInspection | undefined;
let shownSlabLocale: Locale | undefined;
const fillingDepth = element<HTMLDetailsElement>("filling-depth-edit");
const fillingDepthTitle = element("filling-depth-title");
const fillingDepthNote = element("filling-depth-note");
const fillingDepthForm = element<HTMLFormElement>("filling-depth-form");
const fillingDepthFields = element<HTMLFieldSetElement>("filling-depth-fields");
const fillingDepthLabel = element("filling-depth-label");
const fillingDepthValue = element<HTMLInputElement>("filling-depth-value");
const fillingDepthApply = element<HTMLButtonElement>("filling-depth-apply");
type FillingDepthInspection = NonNullable<ReturnType<typeof inspectIfc4x3FillingThicknessSteps> extends Generator<unknown, infer Result, unknown> ? Result : never>;
let fillingDepthOwner: string | undefined;
let fillingDepthRevision: number | undefined;
let fillingDepthRead: FillingDepthInspection | null | undefined;
const duplicateWall = element<HTMLDetailsElement>("duplicate-wall");
const duplicateWallForm = element<HTMLFormElement>("duplicate-wall-form");
const duplicateX = element<HTMLInputElement>("duplicate-wall-x");
const duplicateY = element<HTMLInputElement>("duplicate-wall-y");
const duplicateApply = element<HTMLButtonElement>("duplicate-wall-apply");
const deleteOccurrence = element<HTMLDetailsElement>("delete-occurrence");
const deleteApply = element<HTMLButtonElement>("delete-occurrence-apply");
const spatialBrowser = element("spatial-browser");
const spatialOpen = element<HTMLButtonElement>("spatial-open");
const spatialNavigation = element("spatial-navigation");
const spatialTitle = element("spatial-title");
const spatialUp = element<HTMLButtonElement>("spatial-up");
const spatialRows = element<HTMLOListElement>("spatial-rows");
const spatialPrevious = element<HTMLButtonElement>("spatial-previous");
const spatialNext = element<HTMLButtonElement>("spatial-next");
const spatialPageStatus = element("spatial-page");
const spatialPageSize = 64;
let spatialParent = "";
let spatialPage = 0;
const wallAuthoring = element<HTMLDetailsElement>("wall-authoring");
const wallForm = element<HTMLFormElement>("wall-form");
const prismKind = element<HTMLSelectElement>("prism-kind");
const prismStorey = element<HTMLSelectElement>("prism-storey");
const prismStoreyField = element("prism-storey-field");
type PrismStorey = { id: bigint; name: string | undefined };
const prismDefaults = { wall: ["4", "0.2", "3"], slab: ["5", "3", "0.25"], column: ["0.4", "0.4", "3"], "round-column": ["0.2", "0.4", "3"], beam: ["4", "0.3", "0.5"] } as const;
type PrismKind = keyof typeof prismDefaults;
let activePrism: PrismKind = "wall";
const prismDrafts = new Map<PrismKind, { name: string; dimensions: string[] }>();
const wallName = element<HTMLInputElement>("wall-name");
const wallLength = element<HTMLInputElement>("wall-length");
const wallThickness = element<HTMLInputElement>("wall-thickness");
const wallHeight = element<HTMLInputElement>("wall-height");
const wallX = element<HTMLInputElement>("wall-x");
const wallY = element<HTMLInputElement>("wall-y");
const wallCreate = element<HTMLButtonElement>("wall-create");
const draftSave = element<HTMLButtonElement>("draft-save");
const draftResume = element<HTMLButtonElement>("draft-resume");
const draftStatus = element("draft-status");
const draftCopy = element<HTMLButtonElement>("draft-copy");
const draftChooser = element<HTMLDialogElement>("draft-chooser");
const draftDocuments = element<HTMLSelectElement>("draft-documents");
const draftRevisions = element<HTMLSelectElement>("draft-revisions");
const draftDocumentsNext = element<HTMLButtonElement>("draft-documents-next");
const draftRevisionsNext = element<HTMLButtonElement>("draft-revisions-next");
const draftOpen = element<HTMLButtonElement>("draft-open");
const draftClose = element<HTMLButtonElement>("draft-close");
const draftChooserStatus = element("draft-chooser-status");
const draftDocumentsPrevious = element<HTMLButtonElement>("draft-documents-previous");
const draftRevisionsPrevious = element<HTMLButtonElement>("draft-revisions-previous");
const diagnostics = element<HTMLDetailsElement>("diagnostics");
const refineOpenings = element<HTMLButtonElement>("refine-openings");
const findingSummary = element("diagnostic-title");
const findingRows = element<HTMLOListElement>("diagnostic-rows");
const findingPrevious = element<HTMLButtonElement>("diagnostic-previous");
const findingNext = element<HTMLButtonElement>("diagnostic-next");
const entity = element<HTMLSelectElement>("entity");
const search = element<HTMLInputElement>("entity-search");
const searchPrevious = element<HTMLButtonElement>("search-previous");
const searchNext = element<HTMLButtonElement>("search-next");
const searchResult = element<HTMLSpanElement>("search-result");
const field = element<HTMLSelectElement>("field");
const name = element<HTMLTextAreaElement>("name");
const canvas = element<HTMLCanvasElement>("view");
const status = element<HTMLParagraphElement>("status");
const retryImport=document.createElement("button");retryImport.type="button";retryImport.id="ifc-import-retry";retryImport.hidden=true;status.after(retryImport);
let retryImportRead:((control:OperationControl)=>Promise<OpenInput|undefined>)|undefined;
retryImport.onclick=()=>{const read=retryImportRead;if(!read||!replacementAvailable(locale))return;requestReplacement(read,retryImport)};
const documentFilename = element("document-filename");
const pan = element<HTMLButtonElement>("pan");
const fit = element<HTMLButtonElement>("fit");
const focusSelection = element<HTMLButtonElement>("focus-selection");
const wallDepthUnits = new WeakMap<Model,{product:string;unit:DepthLengthUnit}>();
const columnDepthUnits = new WeakMap<Model,{product:string;revision:string;unit:DepthLengthUnit;editScope:"depth"|"quantities"|"read-only"}>();
function isEarlierWallDepth(edition: string | undefined, type: string | undefined): boolean {
  return (edition === "IFC2X3" || edition === "IFC4") && type === "IFCWALLSTANDARDCASE";
}
const depthUnitSymbols:Readonly<Record<number,string>>={[-18]:"am",[-15]:"fm",[-12]:"pm",[-9]:"nm",[-6]:"µm",[-3]:"mm",[-2]:"cm",[-1]:"dm",0:"m",1:"dam",2:"hm",3:"km",6:"Mm",9:"Gm",12:"Tm",15:"Pm",18:"Em"};
const depthUnitSymbol=(scale:number)=>depthUnitSymbols[scale]??("10^"+scale+" m");
const depthInspect=document.createElement("button"),depthInspection=document.createElement("output");depthInspect.type="button";depthInspect.id="ifc-column-depth-inspect";depthInspection.id="ifc-column-depth-inspection";depthInspection.setAttribute("role","status");depthInspection.setAttribute("aria-live","polite");let depthInspectionKey="",depthInspectionSource:unknown,depthInspectionView:unknown;let depthInspectionValue:{kind:"reading"|"unavailable"}|{kind:"value";text:string}|undefined;const updateDepthInspection=()=>{const state=depthInspectionValue;const text=!state?"":state.kind==="value"?(locale==="de"?"Extrusionstiefe: ":"Extrusion depth: ")+state.text:state.kind==="reading"?(locale==="de"?"Tiefe wird gelesen …":"Reading depth …"):(locale==="de"?"Tiefe für diesen Körper nicht verfügbar.":"Depth is unavailable for this body.");if(depthInspection.textContent!==text)depthInspection.textContent=text;};const depthLabel=document.createElement("label"),depthInput=document.createElement("input"),depthApply=document.createElement("button");depthInput.id="ifc-column-depth";depthInput.inputMode="decimal";depthInput.maxLength=128;depthLabel.htmlFor=depthInput.id;depthApply.type="button";depthApply.id="ifc-column-depth-apply";const depthQuantityNote = document.createElement("p");
const columnUnitNote=document.createElement("p");columnUnitNote.id="ifc-column-unit-note";columnUnitNote.hidden=true;
depthQuantityNote.id = "ifc-depth-quantity-note";
apply.after(depthInspect,depthInspection,depthLabel,depthInput,depthApply,depthQuantityNote,columnUnitNote);
const selectedPreviewButton=document.createElement("button");selectedPreviewButton.type="button";selectedPreviewButton.id="selected-preview";focusSelection.after(selectedPreviewButton);
const selectedPreviewStatus=document.createElement("span");selectedPreviewStatus.setAttribute("role","status");selectedPreviewStatus.setAttribute("aria-live","polite");selectedPreviewButton.after(selectedPreviewStatus);
const lowerWireButton=document.createElement('button');lowerWireButton.type='button';lowerWireButton.id='lower-wire-show';selectedPreviewStatus.after(lowerWireButton);
const lowerWireStop=document.createElement('button');lowerWireStop.type='button';lowerWireStop.id='lower-wire-stop';lowerWireStop.hidden=true;lowerWireButton.after(lowerWireStop);
const lowerWireStatus=document.createElement('span');lowerWireStatus.id='lower-wire-status';lowerWireStatus.setAttribute('role','status');lowerWireStatus.setAttribute('aria-live','polite');lowerWireStop.after(lowerWireStatus);
let lowerWireEvidence:Awaited<ReturnType<typeof inspectRoleWire>>|undefined;let lowerWireController:AbortController|undefined;let lowerWireMessage:'idle'|'working'|'done'|'cancelled'|'failed'='idle';
const selectedPreviewBases=new WeakMap<Model,{base:Preview;product:string;edit:object}>();

function selectedBodyOutdated(owner:Model,id:string){
  const loaded=selectedPreviewBases.get(owner);
  return loaded?.product===id&&loaded.edit!==editIdentity;
}

function needsSelectedBody(owner:Model,id:string){
  return !owner.productMeshes.has(id)||selectedBodyOutdated(owner,id);
}

/** 👁️ Allows source preview publication while unrelated objects are hidden. */
function canLoadSelectedBodyInView(owner: Model, id: string): boolean {
  return !owner.isolation && !owner.typePreview && !owner.visibility?.hidden.has(id);
}
const viewDirection = element<HTMLSelectElement>("view-direction");
const axisToggle = element<HTMLButtonElement>("reference-axes");
const directrixToggle = element<HTMLButtonElement>("swept-directrix");
const wireframeToggle = element<HTMLButtonElement>("wireframe");
const surfaceEdgesToggle = element<HTMLButtonElement>("surface-edges");
const isolate = element<HTMLButtonElement>("isolate");
const hideSelection = element<HTMLButtonElement>("hide-selection");
const showHidden = element<HTMLButtonElement>("show-hidden");
const sectionControls = element<HTMLFieldSetElement>("section-controls");
const sectionEnabled = element<HTMLInputElement>("section-enabled");
const sectionAxis = element<HTMLSelectElement>("section-axis");
const sectionSide = element<HTMLSelectElement>("section-side");
const sectionOffset = element<HTMLInputElement>("section-offset");
const sectionStatus = element<HTMLOutputElement>("section-status");
const measure = element<HTMLButtonElement>("measure");
const measureCenter = element<HTMLButtonElement>("measure-center");
const measureTarget = element<HTMLSelectElement>("measure-target");
const measureTargetControl = element("measure-target-control");
const measureSnap = element<HTMLButtonElement>("measure-snap");
const measureClear = element<HTMLButtonElement>("measure-clear");
const measureControls = element("measure-controls");
const measureStatus = element("measure-status");
const measureVertexPrevious=document.createElement("button"),measureVertexNext=document.createElement("button"),measureVertexUse=document.createElement("button");for(const button of [measureVertexPrevious,measureVertexNext,measureVertexUse])button.type="button";measureVertexPrevious.id="measure-vertex-previous";measureVertexNext.id="measure-vertex-next";measureVertexUse.id="measure-vertex-use";measureCenter.before(measureVertexPrevious,measureVertexNext,measureVertexUse);const measureVertexMarker=document.createElement("span");measureVertexMarker.id="measure-vertex-marker";measureVertexMarker.hidden=true;measureVertexMarker.setAttribute("aria-hidden","true");measureVertexMarker.style.cssText="position:absolute;pointer-events:none;z-index:2;width:16px;height:16px;border:3px solid #ffda92;border-radius:50%;box-shadow:0 0 0 2px #101923;transform:translate(-50%,-50%)";canvas.after(measureVertexMarker);
const measureNotice = document.createElement("span");
measureNotice.id = "measure-notice";
measureNotice.hidden = true;
measureNotice.style.flexBasis = "100%";
measureNotice.setAttribute("role", "status");
measure.after(measureNotice);
const dropOverlay = element("drop-overlay");
const materialButton = element<HTMLButtonElement>("inspect-materials");
const materials = createMaterialPanel({
  group: element("material-browser"), inspect: materialButton, view: element("material-view"),
  title: element("material-title"), description: element("material-description"), status: element("material-status"),
  attributes: element("material-attributes"), rows: element<HTMLOListElement>("material-rows"),
  back: element<HTMLButtonElement>("material-back"), pages: element("material-pages"),
  previous: element<HTMLButtonElement>("material-previous"), next: element<HTMLButtonElement>("material-next"),
  authoring: element<HTMLDetailsElement>("create-material-assignment"), form: element<HTMLFormElement>("material-create-form"),
  formTitle: element("material-create-title"), kind: element<HTMLSelectElement>("material-source"), kindLabel: element("material-source-label"),
  newOption: element<HTMLOptionElement>("material-source-new"), existingOption: element<HTMLOptionElement>("material-source-existing"),
  newField: element("material-new-field"), name: element<HTMLInputElement>("material-create-name"), nameLabel: element("material-name-label"),
  existingField: element("material-existing-field"), existing: element<HTMLSelectElement>("material-create-existing"), existingLabel: element("material-existing-label"),
  choices: element("material-choice-pages"), choiceStatus: element("material-choice-status"), choicePrevious: element<HTMLButtonElement>("material-choice-previous"),
  choiceNext: element<HTMLButtonElement>("material-choice-next"), apply: element<HTMLButtonElement>("material-create-apply"),
  remove: element<HTMLButtonElement>("material-remove"),
}, editMaterial, (type,origin,fresh)=>{const owner=model;if(!owner||!owner.entities.has(String(type)))return;requestNavigationSelection(String(type),origin,()=>model===owner&&fresh());});
const propertyGroup = element("property-edit");
const inspectProperties = element<HTMLButtonElement>("inspect-properties");
const propertyForm = element<HTMLFormElement>("property-form");
const propertyCreate = element<HTMLDetailsElement>("create-property");
const propertyCreateForm = element<HTMLFormElement>("create-property-form");
const propertyCreateFields = element<HTMLFieldSetElement>("create-property-fields");
const propertyCreateSet = element<HTMLInputElement>("create-property-set");
const propertyCreateName = element<HTMLInputElement>("create-property-name");
const propertyCreateValue = element<HTMLInputElement>("create-property-value");
const propertyCreateText = element<HTMLTextAreaElement>("create-property-text");
const propertyCreateType = element<HTMLSelectElement>("create-property-type");
const propertyCreateChoice = element<HTMLSelectElement>("create-property-boolean");
const propertyCreateUnknown = element<HTMLOptionElement>("create-property-boolean-unknown");
const propertyCreateApply = element<HTMLButtonElement>("create-property-apply");
let propertyCreateOwner = "";
const propertySelector = element<HTMLSelectElement>("property-selector");
const propertyTypeOpen = element<HTMLButtonElement>("property-type-open");
const propertyValue = element<HTMLTextAreaElement>("property-value");
const propertyNumber = element<HTMLInputElement>("property-number");
const propertyBoolean = element<HTMLSelectElement>("property-boolean");
const propertyUnknown = element<HTMLOptionElement>("property-unknown");
const propertyType = element("property-type");
const propertyApply = element<HTMLButtonElement>("property-apply");
const propertySetType = element<HTMLSelectElement>("property-set-type");
const propertyUnset = element<HTMLButtonElement>("property-unset");
const unsetKinds: Record<string, "text" | "integer" | "real" | "boolean"> = { IFCLABEL:"text", IFCIDENTIFIER:"text", IFCTEXT:"text", IFCINTEGER:"integer", IFCREAL:"real", IFCBOOLEAN:"boolean", IFCLOGICAL:"boolean" };
const propertyStatus = element("property-status");
const propertyPrevious = element<HTMLButtonElement>("property-previous");
const propertyNext = element<HTMLButtonElement>("property-next");
const camera = { ...initialCamera };

let locale: Locale | undefined;
let propertyNumberLocale: Locale | undefined;
let propertyCreateValueLocale: Locale | undefined;
let model: Model | undefined;
let propertySelectionModel:Model|undefined,propertySelectionProduct="",propertySelectionToken:object={};
const earlierProperties=createEarlierPropertyPanel(document,session=>{
 if(!(session instanceof EditionSession))return undefined;
 return {
  heldLabel:model?.source.edition==="IFC2X3"&&model.source.session===session?{
   capture:(revision,tuple,control)=>{const current=model;if(!current||current.source.edition!=="IFC2X3"||current.source.session!==session)throw Error("ifc.label.stale");return session.holdPrivateLabelDraftV1(revision,tuple,control)},
   recheck:(handle,control)=>{const current=model,revision=session.revision;if(!current||current.source.edition!=="IFC2X3"||current.source.session!==session||!revision)throw Error("ifc.label.stale");return session.recheckPrivateLabelDraftV1(handle,revision,control)},
   discard:handle=>session.discardPrivateLabelDraftV1(handle,{signal:AbortSignal.timeout(5000)}),
   apply:async(handle,revision,tuple,value,control)=>{
    const current=model;if(!current||current.source.edition!=="IFC2X3"||current.source.session!==session)throw Error("ifc.label.stale");
    const edit={kind:"setPrivateLabel" as const,...tuple,value};let entered=false,result:Extract<EditionChange,{kind:"property"}>|undefined,failure:unknown;
    await operate("applying",async owned=>{
     entered=true;const active=operation?.controller,cancel=()=>{if(operation?.controller===active)active?.abort(control.signal.reason)};
     control.signal.addEventListener("abort",cancel,{once:true});if(control.signal.aborted)cancel();
     try{const applied=await session.applyPrivateLabelDraftV1(handle,revision,value,owned);if(!("kind" in applied)||applied.kind!=="property")throw Error("ifc.label.stale");result=applied;if(!applied.unchanged)showEditionEdit(current,applied,edit)}
     catch(error){failure=error;throw error}finally{control.signal.removeEventListener("abort",cancel)}
    });
    if(!entered)throw Error("ifc.label.busy");if(failure!==undefined)throw failure;if(!result)throw Error("ifc.label.stale");return result;
   }
  }:undefined,
  canEditReportedQuantity:model?.source.edition==="IFC2X3",
  canEditTypeLabel:model?.source.edition==="IFC4",
  checkPrivateTypeLabel:(revision,tuple,requestId,control)=>session.checkPrivateTypeLabel(revision,tuple,requestId,control),
  editTypeLabelAtRevision:async(revision,edit,control)=>{const current=model;if(!current||current.source.edition!=="IFC4"||current.source.session!==session)throw Error("ifc.type-label.stale");let entered=false,result:Extract<EditionChange,{kind:"type-property"}>|undefined,failure:unknown;await operate("applying",async owned=>{entered=true;const active=operation?.controller,cancel=()=>{if(operation?.controller===active)active?.abort(control.signal.reason)};control.signal.addEventListener("abort",cancel,{once:true});if(control.signal.aborted)cancel();try{const applied=await session.editTypeLabelAtRevision(revision,edit,owned);if(!("kind" in applied)||applied.kind!=="type-property")throw Error("ifc.type-label.stale");result=applied;if(!applied.unchanged)showEditionEdit(current,applied,edit)}catch(error){failure=error;throw error}finally{control.signal.removeEventListener("abort",cancel)}});if(!entered)throw Error("ifc.type-label.busy");if(failure!==undefined)throw failure;if(!result)throw Error("ifc.type-label.stale");return result},
  canForkIdentifier:model?.source.edition==="IFC2X3",
  forkIdentifierAtRevision:async(revision,edit,control)=>{const current=model;if(!current||current.source.edition!=="IFC2X3"||current.source.session!==session)throw Error("ifc.fork.stale");let entered=false,result:Extract<EditionChange,{kind:"fork-property"}>|undefined,failure:unknown;await operate("applying",async owned=>{entered=true;const active=operation?.controller;const cancel=()=>{if(operation?.controller===active)active?.abort(control.signal.reason)};control.signal.addEventListener("abort",cancel,{once:true});if(control.signal.aborted)cancel();try{const applied=await session.forkIdentifierAtRevision(revision,edit,owned);if(!("kind" in applied)||applied.kind!=="fork-property")throw Error("ifc.fork.stale");result=applied;if(!applied.unchanged)showEditionEdit(current,applied,edit)}catch(error){failure=error;throw error}finally{control.signal.removeEventListener("abort",cancel)}});if(!entered)throw Error("ifc.fork.busy");if(failure!==undefined)throw failure;if(!result)throw Error("ifc.fork.stale");return result},
  readProperties:(product,requestId,control)=>session.readProperties(product,requestId,control),
  checkPrivateLabel:(revision,tuple,requestId,control)=>session.checkPrivateLabel(revision,tuple,requestId,control),
  checkPrivateScalar:(revision,tuple,requestId,type,control)=>session.checkPrivateScalar(revision,tuple,requestId,type,control),
  editPropertyAtRevision:async(revision,edit,control)=>{
   const current=model;
   if(!current||current.source.edition==="IFC4X3_ADD2"||current.source.session!==session)throw Error("ifc.label.stale");
   let entered=false,result:Extract<EditionChange,{kind:"property"}>|undefined,failure:unknown;
   await operate("applying",async owned=>{
    entered=true;const active=operation?.controller;
    const cancel=()=>{if(operation?.controller===active)active?.abort(control.signal.reason);};
    control.signal.addEventListener("abort",cancel,{once:true});if(control.signal.aborted)cancel();
    try{const applied=await session.editPropertyAtRevision(revision,edit,owned);if(!("kind" in applied)||applied.kind!=="property")throw Error("ifc.label.stale");result=applied;if(!applied.unchanged)showEditionEdit(current,applied,edit);}
    catch(error){failure=error;throw error;}
    finally{control.signal.removeEventListener("abort",cancel);}
   });
   if(!entered)throw Error("ifc.label.busy");
   if(failure!==undefined)throw failure;
   if(!result)throw Error("ifc.label.stale");
   return result;
  },
  editPrivateScalarAtRevision:async(revision,edit,control)=>{
   const current=model;
   if(!current||current.source.edition==="IFC4X3_ADD2"||current.source.session!==session)throw Error("ifc.scalar.stale");
   let entered=false,result:Extract<EditionChange,{kind:"property-scalar"}>|undefined,failure:unknown;
   await operate("applying",async owned=>{
    entered=true;const active=operation?.controller;
    const cancel=()=>{if(operation?.controller===active)active?.abort(control.signal.reason);};
    control.signal.addEventListener("abort",cancel,{once:true});if(control.signal.aborted)cancel();
    try{const applied=await session.editPrivateScalarAtRevision(revision,edit,owned);if(!("kind" in applied)||applied.kind!=="property-scalar")throw Error("ifc.scalar.stale");result=applied;if(!applied.unchanged)showEditionEdit(current,applied,edit);}
    catch(error){failure=error;throw error;}
    finally{control.signal.removeEventListener("abort",cancel);}
   });
   if(!entered)throw Error("ifc.scalar.busy");
   if(failure!==undefined)throw failure;
   if(!result)throw Error("ifc.scalar.stale");
   return result;
  }
 };
},()=>{},4096,true,requestEarlierPropertySwitch,refreshUnloadProtection);
let recoveryCapture: {
  model: Model;
  sourceId: string;
  seed: readonly unknown[];
  sessionId?: string;
  recorder?: RecoveryRecorder;
} | undefined;
const recoveryWriter: RecoveryWriter = { appendRecovery, readRecoveryBatch, discardRecovery };
const recoveryPanel = createRecoveryPanel(draftResume, draftStatus, {
  list: listRecoveries,
  restore: (entry, origin) => requestReplacement(async control => {
    try {
      const draft = await readRecovery(entry.ref, entry.head, control.signal,
        (completed, total) => control.progress?.({ phase: "draft-storage", completed, total }));
      return { original: draft.source, filename: draft.filename, draft, recovery: true };
    } catch (failure) {
      control.signal.throwIfAborted();
      const stale = failure instanceof Error && ["recovery.conflict", "recovery.retired", "recovery.stale-identity"].includes(failure.message);
      recoveryPanel.showState(stale ? "restoreChanged" : "restoreFailed");
      return undefined;
    }
  }, origin),
  discard: (entry, signal) => discardRecovery(entry.ref, entry.head, signal),
  retry: () => recoveryCapture?.recorder?.retry(),
  activeSession: () => recoveryCapture?.sessionId,
});

function replaceRecoveryCapture(current: Model, seed: readonly unknown[]): void {
  const prior = recoveryCapture;
  recoveryCapture = { model: current, sourceId: prior?.model === current ? prior.sourceId : crypto.randomUUID(), seed };
  recoveryPanel.showState();
  void prior?.recorder?.retire().catch(() => undefined);
}

function rememberAcceptedCommand(current: Model, command: unknown): void {
  const capture = recoveryCapture;
  if (model !== current || capture?.model !== current) return;
  if (!capture.recorder) {
    const sessionId = crypto.randomUUID();
    const ref = { sessionId, sourceId: capture.sourceId, generation: crypto.randomUUID() };
    capture.sessionId = sessionId;
    capture.recorder = new RecoveryRecorder({
      writer: recoveryWriter, ref, maxCommands: Math.min(draftSchema.properties.commands.maxItems, RECOVERY_MAX_COMMANDS), maxBatch: 32,
      seed: { version: 1, source: current.original, filename: current.filename, edition: current.source.edition, commands: capture.seed },
      nextId: () => crypto.randomUUID(),
      announce: state => { if (recoveryCapture === capture && model === current) recoveryPanel.showState(state); },
    });
  }
  capture.recorder.record(command);
}

let acceptedEdits = false;
let loadedTextField = "";
let loadedDocumentName = "";
let unloadProtection = false;
let textDraftEpoch = 0;
const hasPendingTextEdit = () => model !== undefined && (name.value !== loadedTextField || documentName.value !== loadedDocumentName);
let editIdentity: object = {};
function protectUnsavedEdits(event: BeforeUnloadEvent): void {
  event.preventDefault();
}
let unloadReconcileQueued=false;
function armUnloadProtection():void {if(!unloadProtection){unloadProtection=true;window.addEventListener("beforeunload",protectUnsavedEdits);}}
function reconcileUnloadProtection():void {const current=model,active=acceptedEdits||hasPendingTextEdit()||!!current&&diagnosticDraftPending(current);if(active)armUnloadProtection();else if(unloadProtection){unloadProtection=false;window.removeEventListener("beforeunload",protectUnsavedEdits);}}
function refreshUnloadProtection():void {if(unloadReconcileQueued)return;unloadReconcileQueued=true;queueMicrotask(()=>{unloadReconcileQueued=false;reconcileUnloadProtection();});}
function updateAcceptedEdits(dirty: boolean): void {
  acceptedEdits = dirty;
  if(dirty)armUnloadProtection();
  refreshUnloadProtection();
}
function textDraftChanged(): void {
  textDraftEpoch++;
  refreshUnloadProtection();
}
name.addEventListener("input", textDraftChanged);
documentName.addEventListener("input", textDraftChanged);
function showLoadedDocumentName(value: string): void {
  documentName.value = value;
  loadedDocumentName = documentName.value;
  refreshUnloadProtection();
}
type ActiveOperation = { kind: OperationKind; controller: AbortController; phase: Label; progress: string };
let operation: ActiveOperation | undefined;
let frame = 0;
type GridAxisInspection = {
  owner: Model; source: ModelSource; grid: string; revision: number; rows: GridAxisTag[];
  selected: bigint | undefined; page: number; conflict: boolean;
};
let gridAxisInspection: GridAxisInspection | undefined;
const gridAxisPageSize = 48;
const gridAxisInspect = element<HTMLButtonElement>("grid-axis-inspect");
const gridAxisForm = element<HTMLFormElement>("grid-axis-tag-form");
const gridAxisSelect = element<HTMLSelectElement>("grid-axis-select");
const gridAxisTag = element<HTMLInputElement>("grid-axis-tag");
const gridAxisApply = element<HTMLButtonElement>("grid-axis-apply");
const gridAxisUnset = element<HTMLButtonElement>("grid-axis-unset");
const gridAxisReset = element<HTMLButtonElement>("grid-axis-reset");
const gridAxisPrevious = element<HTMLButtonElement>("grid-axis-previous");
const gridAxisNext = element<HTMLButtonElement>("grid-axis-next");
const gridAxisPages = element("grid-axis-pages");
const gridAxisStatus = element("grid-axis-status");

function selectedGridAxis(state = gridAxisInspection): GridAxisTag | undefined {
  return state?.rows.find(row=>row.axis===state.selected);
}

function gridAxisCurrent(owner: Model | undefined, state = gridAxisInspection): boolean {
  return !!(owner && state?.owner === owner && owner.source === state.source &&
    owner.source.edition === "IFC4X3_ADD2" && (owner.source.history?.revision ?? 0) === state.revision &&
    state.grid === committedEntity && state.grid === entity.value);
}

function gridAxisDirty(owner: Model | undefined): boolean {
  const state = gridAxisInspection, row = selectedGridAxis(state);
  return !!(row && owner && state?.owner === owner && state.grid === committedEntity &&
    (state.conflict || gridAxisTag.value !== (row.tag ?? "")));
}

function renderGridAxisPage(state: GridAxisInspection): void {
  const options = document.createDocumentFragment();
  for (const axis of state.rows.slice(state.page*gridAxisPageSize,(state.page+1)*gridAxisPageSize)) {
    const option = document.createElement("option");
    option.value = String(axis.axis);
    option.textContent = axis.direction + " · #" + axis.axis + (axis.tag ? " · " + axis.tag : "");
    options.append(option);
  }
  gridAxisSelect.replaceChildren(options);
  if (state.selected !== undefined) gridAxisSelect.value = String(state.selected);
}

function updateGridAxisControls(): void {
  const owner = model, state = gridAxisInspection;
  const eligible = !!(locale && owner?.source.edition === "IFC4X3_ADD2" && !owner.typePreview &&
    owner.entities.get(entity.value)?.typeName === "IFCGRID");
  if (state && (state.owner !== owner || state.grid !== committedEntity)) gridAxisInspection = undefined;
  const active = eligible ? gridAxisInspection : undefined;
  const row = active && selectedGridAxis(active);
  const busy = !!operation, current = !!active && gridAxisCurrent(owner,active), dirty = gridAxisDirty(owner);
  gridAxisInspect.hidden = !eligible;
  gridAxisInspect.disabled = !eligible || busy || (current && dirty);
  gridAxisForm.hidden = !active?.rows.length;
  gridAxisSelect.disabled = busy || !current || dirty;
  gridAxisTag.disabled = busy || !current || !row?.editable || !!active?.conflict;
  gridAxisApply.disabled = gridAxisTag.disabled || !dirty;
  gridAxisUnset.disabled = gridAxisTag.disabled || !row?.optional || row.tag === undefined;
  gridAxisReset.disabled = busy || !dirty;
  const count = Math.ceil((active?.rows.length ?? 0)/gridAxisPageSize);
  gridAxisPages.hidden = count < 2;
  gridAxisPrevious.disabled = gridAxisSelect.disabled || !active?.page;
  gridAxisNext.disabled = gridAxisSelect.disabled || (active?.page ?? 0)+1 >= count;
  if (locale) {
    const text=labels[locale];
    gridAxisInspect.textContent = text.gridInspect;
    element("grid-axis-select-label").textContent = text.gridAxis;
    element("grid-axis-tag-label").textContent = text.gridTag;
    gridAxisApply.textContent = text.gridApply;
    gridAxisUnset.textContent = text.gridUnset;
    gridAxisReset.textContent = text.gridReset;
    gridAxisPrevious.textContent = text.gridPrevious;
    gridAxisNext.textContent = text.gridNext;
    gridAxisStatus.textContent = !active ? "" : active.conflict ? text.gridConflict :
      !current ? text.gridRefresh : !active.rows.length ? text.gridEmpty : !row?.editable ? text.gridShared : "";
  }
  gridAxisStatus.hidden = !eligible || !gridAxisStatus.textContent;
}
function selectGridAxis(state:GridAxisInspection, row:GridAxisTag | undefined): void {
  state.selected = row?.axis;
  state.conflict = false;
  gridAxisTag.value = row?.tag ?? "";
  renderGridAxisPage(state);
  updateControls();
}

gridAxisInspect.onclick = () => {
  const owner=model,source=owner?.source,grid=committedEntity;
  if (!owner || !source || source.edition!=="IFC4X3_ADD2" || gridAxisInspect.disabled) return;
  const previous=gridAxisInspection, selected=selectedGridAxis(previous), submitted=gridAxisTag.value;
  const preserve=gridAxisDirty(owner), revision=source.history?.revision??0;
  void operate("previewing",async control=>{
    const snapshot=source.history?await source.history.readSnapshot(editControl(control)):source.snapshot;
    const rows=await inspectGridAxisTags(snapshot,BigInt(grid),control);
    control.signal.throwIfAborted();
    if (model!==owner || owner.source!==source || grid!==committedEntity || grid!==entity.value || (source.history?.revision??0)!==revision) return;
    const index=Math.max(0,rows.findIndex(row=>row.axis===selected?.axis));
    const picked=rows[index];
    const state:GridAxisInspection={owner,source,grid,revision,rows,selected:picked?.axis,page:Math.floor(index/gridAxisPageSize),conflict:false};
    if (preserve && !picked) throw Error("grid.axisStale");
    const latest=gridAxisTag.value;
    if (latest!==submitted && !picked) throw Error("grid.axisStale");
    gridAxisInspection=state;
    selectGridAxis(state,picked);
    if (preserve || latest!==submitted) {
      gridAxisTag.value=latest;
      state.conflict=picked?.axis!==selected?.axis||picked?.tag!==selected?.tag;
      updateControls();
    }
  });
};
gridAxisSelect.onchange = () => {
  const state=gridAxisInspection;
  if (!state || gridAxisSelect.disabled) return;
  selectGridAxis(state,state.rows.find(row=>String(row.axis)===gridAxisSelect.value));
};
gridAxisTag.oninput = updateControls;
gridAxisReset.onclick = () => {
  const state=gridAxisInspection;
  if (state && !gridAxisReset.disabled) selectGridAxis(state,selectedGridAxis(state));
};
function pageGridAxes(delta:number):void {
  const state=gridAxisInspection;
  if (!state || (delta<0?gridAxisPrevious:gridAxisNext).disabled) return;
  state.page+=delta;
  selectGridAxis(state,state.rows[state.page*gridAxisPageSize]);
}
gridAxisPrevious.onclick=()=>pageGridAxes(-1);
gridAxisNext.onclick=()=>pageGridAxes(1);

function currentGridAxisTagChange(current:Model, diff:IfcDiff) {
  const state=gridAxisInspection, changes=diff.entities;
  if (state?.owner!==current || state.source!==current.source || diff.fileName || diff.fileDescription || diff.fileSchema ||
      changes?.added?.length || changes?.removed?.length || changes?.modified?.length!==1) return;
  const change=changes.modified[0]!, args=change.diff.args;
  const row=state.rows.find(axis=>axis.axis===change.id);
  if (!row?.editable || change.diff.name!==undefined || change.diff.complex!==undefined ||
      args?.added?.length || args?.removed?.length || args?.modified?.length!==1) return;
  const {index,value}=args.modified[0]!;
  if (index!==row.index || value.kind!=="string" && value.kind!=="unset") return;
  return {state,row,tag:value.kind==="string"?value.value:undefined};
}

function editGridAxisTag(value:string|undefined):void {
  const owner=model,source=owner?.source,row=selectedGridAxis();
  if (!owner || !source || source.edition!=="IFC4X3_ADD2" || !row || !gridAxisCurrent(owner) || gridAxisTag.disabled) return;
  const submitted=gridAxisTag.value;
  void operate("applying",async control=>{
    const options=editControl(control);
    const history=source.history??await IfcEditHistory.create(source.snapshot,"persistedLocal",options);
    const revision=history.revision;
    const snapshot=await history.readSnapshot(options);
    if (!gridAxisCurrent(owner)) throw Error("grid.axisStale");
    const mutation=await prepareGridAxisTag(snapshot,row,value,control);
    if (!mutation) return;
    if (!gridAxisCurrent(owner) || history.revision!==revision) throw Error("grid.axisStale");
    const event=await history.executeAsync(mutation,revision,options);
    showEdit(owner,history,event,submitted);
  });
}
gridAxisForm.onsubmit=event=>{event.preventDefault();if(!gridAxisApply.disabled)editGridAxisTag(gridAxisTag.value);};
gridAxisUnset.onclick=()=>{if(!gridAxisUnset.disabled)editGridAxisTag(undefined);};

let axisOn = false;
let directrixOn = false;
let directrixCache: {kind?:'advanced-wire';owner:Model;source:ModelSource;edit:object;revision:number;selected:string;view:Preview;lines:[Point,Point][];bounds:MeshBounds}|undefined;
function directrixVisible(owner:Model,view:Preview,cache:typeof directrixCache):boolean{return !!(directrixOn&&cache&&directrixCache===cache&&model===owner&&owner===cache.owner&&owner.source===cache.source&&editIdentity===cache.edit&&(owner.source.history?.revision??0)===cache.revision&&committedEntity===cache.selected&&placedPreview(owner)===view&&cache.view===view&&!owner.typePreview&&!activeSection(owner)&&!owner.visibility?.hidden.has(committedEntity)&&(!owner.isolation||owner.isolation.id===committedEntity));}
type AxisFraming=Pick<Preview,"bounds"|"center"|"radius">;
function lowerWireFraming(owner:Model,view:Preview):AxisFraming|undefined{const item=directrixCache;if(!item||item.kind!=='advanced-wire'||!directrixVisible(owner,view,item))return;const bounds=item.bounds,center:Point=[(bounds.min[0]+bounds.max[0])/2,(bounds.min[1]+bounds.max[1])/2,(bounds.min[2]+bounds.max[2])/2],radius=Math.hypot(bounds.max[0]-bounds.min[0],bounds.max[1]-bounds.min[1],bounds.max[2]-bounds.min[2])/2;return radius>0?{bounds,center,radius}:undefined;}

let axisCache: {owner:Model; source:ModelSource; edit:object; revision:number; lines:AxisLine[]; framing?:AxisFraming; gridBounds:ReadonlyMap<string,MeshBounds>} | undefined;
let wireframe = false;
let surfaceEdges = true;
type FrameInput={directrix:typeof directrixCache;axis:typeof axisCache;owner:Model;view:Preview;typeId:string|undefined;camera:Camera;width:number;height:number;pixelRatio:number;section:SectionPlane|undefined;wireframe:boolean;retainSourceVertices:boolean};
let pendingFrame: { input:FrameInput; protected:boolean; queued:boolean; cancel:()=>void } | undefined;
let protectNextFrame=false;
type RenderedFrame = {
  input:FrameInput; view: Preview; faces: PreviewFace[]; width: number; height: number; pixelRatio: number; camera: Camera;
  section?: SectionPlane; wireframe: boolean; projection: ReturnType<typeof previewProjection>; gridTargets:readonly ReferenceGridMeasureTarget[]; visibleAxisLines: number; pickIndex?: PreviewPickIndex;
};
let rendered: RenderedFrame | undefined;
let frameFailure: {owner:Model;view:Preview} | undefined;
let measuring = false;
let snapEnabled = false;
let measured: Point[] = [];
let measureLastKind:"vertex"|"fallback"|undefined;
let keyboardSelection:{frame:RenderedFrame;vertices:KeyboardVertex[];index:number}|undefined,keyboardAnchor:{input:FrameInput;point:Point}|undefined,keyboardPending:{frame:RenderedFrame;generation:number}|undefined,keyboardIssue:"limited"|"none"|undefined;
let pickGeneration = 0;
let searchGeneration = 0;
let searchPending = false;
let matched: readonly string[] = [];
let lastTextSearch: { model: Model; language: Locale; query: string; ids: readonly string[] } | undefined;
let entityPage = 0;
let propertyPage = 0;
let draftMessage: DraftStatus | undefined;
let findingView: Preview | undefined;
let findingPage = 0;
const findingsPerPage = 80;

function setStatus(key: Label, details = ""): void {
  if (!locale) return;
  status.textContent = labels[locale][key] + (details ? " · " + details : "");
}

function showDraft(message?: DraftStatus): void {
  draftMessage = message;
  draftCopy.hidden = message !== "draftConflict";
  draftStatus.textContent = locale && message ? labels[locale][message] + (message === "draftRestored" && model?.binding.loadedRevision != null ? " · " + labels[locale].draftOrigin + " " + model.binding.loadedRevision + " · " + labels[locale].draftPending : "") : "";
}

function placedPreview(current: Model | undefined): Preview | undefined {
  return current?.isolation?.view ?? current?.visibility?.view ?? current?.placed;
}

function axisFraming(lines:readonly AxisLine[]):AxisFraming|undefined {
 const min:Point=[Infinity,Infinity,Infinity],max:Point=[-Infinity,-Infinity,-Infinity];
 for(const line of lines){
  for(const point of line.points)for(let axis=0;axis<3;axis++){
   min[axis]=Math.min(min[axis]!,point[axis]!);
   max[axis]=Math.max(max[axis]!,point[axis]!);
  }
 }
 if(![...min,...max].every(Number.isFinite))return;
 const center=min.map((value,axis)=>value/2+max[axis]!/2) as Point;
 const radius=Math.hypot(...max.map((value,axis)=>value/2-min[axis]!/2));
 if(radius>0&&Number.isFinite(radius))return {bounds:{min,max},center,radius};
}

function gridSelectionBounds(lines:readonly AxisLine[]):ReadonlyMap<string,MeshBounds> {
 const byId=new Map<string,AxisLine[]>();
 for(const line of lines){
  if(line.kind!=="grid")continue;
  const id=String(line.productId),group=byId.get(id);
  if(group)group.push(line);else byId.set(id,[line]);
 }
 const bounds=new Map<string,MeshBounds>();
 for(const [id,group] of byId){const framing=axisFraming(group);if(framing)bounds.set(id,framing.bounds);}
 return bounds;
}

function activeAxis(owner:Model):typeof axisCache {
 if(axisOn&&!owner.typePreview&&!activeSection(owner)&&axisCache?.owner===owner&&axisCache.source===owner.source&&
    axisCache.edit===editIdentity&&(owner.source.history?.revision??0)===axisCache.revision&&
    (placedPreview(owner)?.meshes.length||!owner.isolation&&axisCache.gridBounds.size>0||!!owner.isolation&&axisCache.gridBounds.has(owner.isolation.id)))return axisCache;
}

function axisProductVisible(owner: Model, id: string): boolean {
  return !owner.visibility?.hidden.has(id) && (!owner.isolation || owner.isolation.id === id);
}

function hasVisibleAxis(owner: Model, axis: typeof axisCache): boolean {
  return !!axis?.lines.some(line => axisProductVisible(owner, String(line.productId)));
}
function referenceAxesAvailable(owner:Model):boolean {
 return !!(placedPreview(owner)?.meshes.length||!owner.isolation&&owner.hasGrid||owner.isolation&&owner.entities.get(owner.isolation.id)?.typeName==="IFCGRID");
}

function updateFrameFailure(): void {
  const active = frameFailure && frameFailure.owner === model && frameFailure.view === (model?.typePreview?.view ?? placedPreview(model));
  previewFrameError.hidden = !locale || !active;
  previewFrameError.textContent = locale && active ? labels[locale].previewFrameError : "";
}

function modelStatus(): void {
  if (!locale) return;
  if (!model) {
    status.textContent = "";
    return;
  }
  const typePreview = model.typePreview;
  const view = typePreview?.view ?? placedPreview(model)!;
  const text = labels[locale];
  const parts = [view.findings.length + " " + text.diagnostics];
  if (typePreview) parts.unshift("#" + typePreview.id);
  if (model.isolation) parts.unshift(text.isolated + " #" + model.isolation.id);
  if (!typePreview && model.visibility) parts.push(model.visibility.hidden.size + " " + text.hiddenObjects);
  if (model.source.edition !== "IFC4X3_ADD2") parts.push(text.editionName);
  if (view.limited) parts.push(text.limited);
  if (view.textures?.size) parts.push(text.typeTexture);
  else if (typePreview && view.meshes.length) parts.push(text.typeLimit);
  if (view.texture?.transformed) parts.push(text.textureTransform);
  if (view.texture?.refused) parts.push(text.textureRefused);
  const key = typePreview ? (view.meshes.length ? "typeReady" : "typeEmpty") : (view.meshes.length ? "ready" : hasVisibleAxis(model, activeAxis(model)) ? "gridReady" : "empty");
  setStatus(key, parts.join(" · "));
  showDiagnostics(view);
}

const diagnosticOwners = new WeakMap<Preview, { model: Model; edit: object }>();
function updateDiagnosticButtons():void {const current=model,stamp=findingView?diagnosticOwners.get(findingView):undefined;for(const button of findingRows.querySelectorAll<HTMLButtonElement>("button[data-diagnostic-id]")){const target=button.dataset.diagnosticId;button.disabled=entity.disabled||!current||!stamp||stamp.model!==current||stamp.edit!==editIdentity||!!current.isolation||!!current.typePreview||!target||!current.entities.has(target);}}
function reauthorizeDiagnostic(current:Model,previous:object):void {const view=placedPreview(current),stamp=view&&diagnosticOwners.get(view);if(model===current&&view&&view===findingView&&stamp?.model===current&&stamp.edit===previous){diagnosticOwners.set(view,{model:current,edit:editIdentity});showDiagnostics(view);}}
let committedEntity = "";
const dirtySelectionForms = new Set<HTMLFormElement>();
const selectionFormIds = new Set(["duplicate-wall-form","slab-cut-form","slab-remove-form","opening-form","opening-filling-form","filling-depth-form","material-create-form","create-property-form"]);
let diagnosticDraftEpoch=0;
const relevantFormIds=new Set([...selectionFormIds,"property-form","extrusion-form","station-form","disk-radius-form","placement-form","rotation-form","grid-axis-tag-form"]);
const formDraftVersions=new WeakMap<HTMLFormElement,number>();
const equivalentFormChanges = new WeakMap<HTMLFormElement, { version: number; rows: readonly { node: HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement; value: string; checked: boolean; bad: boolean }[] }>();
function capturedEquivalentChange(event: Event, target: HTMLElement): boolean {
 if (event.type !== "change") return false;
 const form = target.closest("form"), captured = form && equivalentFormChanges.get(form);
 if (!form || !captured || (formDraftVersions.get(form) ?? 0) !== captured.version) return false;
 const row = captured.rows.find(row => row.node === target);
 return !!row && row.value === row.node.value && row.checked === (row.node instanceof HTMLInputElement && row.node.checked) && row.bad === (row.node instanceof HTMLInputElement && row.node.validity.badInput);
}
const markSelectionDraft = (event: Event) => {const target=event.target;if(!(target instanceof HTMLElement)||capturedNavigationChange(event,target)||capturedEquivalentChange(event,target))return;const form=target.closest("form"),relevant=target===depthInput||target===name||target===documentName||target===field||target===propertySelector||!!form&&relevantFormIds.has(form.id);if(form&&relevantFormIds.has(form.id))formDraftVersions.set(form,(formDraftVersions.get(form)??0)+1);if(form&&selectionFormIds.has(form.id))dirtySelectionForms.add(form);if(target===depthInput||target===name||target===field||target===propertySelector||form&&relevantFormIds.has(form.id))diagnosticDraftEpoch++;if(relevant){if(model)armUnloadProtection();refreshUnloadProtection();}};
document.addEventListener("input",markSelectionDraft,true);document.addEventListener("change",markSelectionDraft,true);document.addEventListener("reset",event=>{const form=event.target;if(!(form instanceof HTMLFormElement)||!relevantFormIds.has(form.id))return;const version=formDraftVersions.get(form)??0;diagnosticDraftEpoch++;if(model)armUnloadProtection();queueMicrotask(()=>{if(!event.defaultPrevented&&(formDraftVersions.get(form)??0)===version)dirtySelectionForms.delete(form);reconcileUnloadProtection();});},true);
type DraftControl=HTMLInputElement|HTMLTextAreaElement|HTMLSelectElement;
function captureSubmittedForm(current:Model,form:HTMLFormElement) {
 const version=formDraftVersions.get(form)??0;
 const controls=()=>Array.from(form.elements).filter((node):node is DraftControl=>node instanceof HTMLInputElement||node instanceof HTMLTextAreaElement||node instanceof HTMLSelectElement);
 const rows=controls().map(node=>({node,value:node.value,checked:node instanceof HTMLInputElement&&node.checked,bad:node instanceof HTMLInputElement&&node.validity.badInput}));
 const fresh=()=>{const now=controls();return model===current&&(formDraftVersions.get(form)??0)===version&&now.length===rows.length&&rows.every((row,index)=>row.node===now[index]&&row.value===row.node.value&&row.checked===(row.node instanceof HTMLInputElement&&row.node.checked)&&row.bad===(row.node instanceof HTMLInputElement&&row.node.validity.badInput));};
 const consume=(edit:IfcEditEvent|undefined)=>{if(edit&&fresh()&&dirtySelectionForms.delete(form)){diagnosticDraftEpoch++;reconcileUnloadProtection();}};
  const consumeEquivalent=()=>{if(!fresh())return;equivalentFormChanges.set(form,{version,rows});if(dirtySelectionForms.delete(form)){diagnosticDraftEpoch++;reconcileUnloadProtection();}};
  return {fresh,consume,consumeEquivalent};
}
type DiagnosticDraftSnapshot={controls:readonly {node:DraftControl;value:string;checked:boolean;bad:boolean}[];earlier:ReturnType<typeof earlierProperties.draftState>};
const diagnosticDraftLimit=65536;
const historyDraftLimit=131072;
function captureDiagnosticDraft(limit=diagnosticDraftLimit):DiagnosticDraftSnapshot|undefined {const controls=new Set<DraftControl>([depthInput,name,field,propertySelector,propertyValue,propertyNumber,propertyBoolean,extrusionDepth,beamSectionWidth,beamSectionHeight,roundRadius,...placementInput,rotationDegrees]);for(const id of relevantFormIds){const form=document.getElementById(id);if(!(form instanceof HTMLFormElement))continue;for(const item of form.elements)if(item instanceof HTMLInputElement||item instanceof HTMLTextAreaElement||item instanceof HTMLSelectElement)controls.add(item);}const earlier=earlierProperties.draftState();let size=typeof earlier[6]==="string"?earlier[6].length:0;if(size>limit)return;const captured:DiagnosticDraftSnapshot["controls"][number][]=[];for(const node of controls){const value=node.value;size+=value.length;if(size>limit)return;captured.push({node,value,checked:node instanceof HTMLInputElement&&node.checked,bad:node instanceof HTMLInputElement&&node.validity.badInput});}return{controls:captured,earlier};}
function sameDiagnosticDraft(a:DiagnosticDraftSnapshot,b:DiagnosticDraftSnapshot):boolean{return a.controls.length===b.controls.length&&a.controls.every((row,index)=>{const next=b.controls[index];return !!next&&row.node.isConnected&&row.node===next.node&&row.value===next.value&&row.checked===next.checked&&row.bad===next.bad;})&&a.earlier.every((value,index)=>value===b.earlier[index]);}
const diagnosticDialog=document.createElement("dialog"),diagnosticMessage=document.createElement("p"),diagnosticKeep=document.createElement("button"),diagnosticDiscard=document.createElement("button");
diagnosticDialog.id="diagnostic-navigation-confirm";diagnosticMessage.id="diagnostic-navigation-message";diagnosticDialog.setAttribute("aria-labelledby",diagnosticMessage.id);diagnosticKeep.id="diagnostic-navigation-keep";diagnosticDiscard.id="diagnostic-navigation-discard";diagnosticKeep.type=diagnosticDiscard.type="button";diagnosticDialog.append(diagnosticMessage,diagnosticKeep,diagnosticDiscard);document.body.append(diagnosticDialog);
type DiagnosticIntent={owner:Model;view:Preview;edit:object;selected:string;generation:number;draftEpoch:number;draft:DiagnosticDraftSnapshot;target:string;origin:HTMLButtonElement};
let diagnosticIntent:DiagnosticIntent|undefined;
function numericGeometryDraftChanged(input:HTMLInputElement,value:number|undefined):boolean {
  return input.validity.badInput || input.valueAsNumber !== value;
}
function diagnosticDraftPending(current:Model):boolean {
 if(depthInput.value!==""||gridAxisDirty(current))return true;
 const slot=current.entities.get(entity.value)?.fields.get(field.value as TextField),plain=(slot?.value??"").replace(/\r\n?/g,"\n");
 if(name.value!==plain||dirtySelectionForms.size||earlierProperties.hasDraft())return true;
 const property=current.source.edition==="IFC4X3_ADD2"?selectedProperty():undefined;
 if(property&&propertyDraftChanged(property))return true;
 const extrusion=current.extrusionByProduct.get(entity.value);if(extrusion&&!extrusionForm.hidden){if(numericGeometryDraftChanged(extrusionDepth,extrusion.value))return true;if(extrusion.section&&(numericGeometryDraftChanged(beamSectionWidth,extrusion.section.width.value)||numericGeometryDraftChanged(beamSectionHeight,extrusion.section.height.value)))return true;if(extrusion.roundColumn&&(roundRadius.validity.badInput||roundRadius.value!==String(extrusion.roundColumn.radius.value)))return true;}
 const disk=current.diskByProduct.get(entity.value);if(disk&&!diskForm.hidden&&numericGeometryDraftChanged(diskRadius,disk.radius))return true;
 const station=current.stationByProduct.get(entity.value);if(station&&!stationForm.hidden&&(numericGeometryDraftChanged(stationStart,station.stations[0].value)||numericGeometryDraftChanged(stationEnd,station.stations[1].value)))return true;
 const placement=current.placementByProduct.get(entity.value);if(placement&&!placementForm.hidden&&placementInput.some((input,index)=>numericGeometryDraftChanged(input,placement.coordinates[index])))return true;
 return !rotationForm.hidden&&(rotationDegrees.validity.badInput||rotationDegrees.value!=="");
}
function validDiagnosticIntent(intent:DiagnosticIntent):boolean {return intent.origin.isConnected&&model===intent.owner&&findingView===intent.view&&(intent.owner.typePreview?.view??placedPreview(intent.owner))===intent.view&&editIdentity===intent.edit&&entity.value===intent.selected&&pickGeneration===intent.generation&&diagnosticDraftEpoch===intent.draftEpoch&&(()=>{const draft=captureDiagnosticDraft();return !!draft&&sameDiagnosticDraft(intent.draft,draft);})()&&!entity.disabled&&!intent.owner.isolation&&!intent.owner.typePreview&&intent.owner.entities.has(intent.target)&&!replaceModel.open&&!draftChooser.open&&!recoveryPanel.isOpen();}
function settleDiagnosticIntent(accept:boolean):void {const intent=diagnosticIntent;diagnosticIntent=undefined;if(diagnosticDialog.open)diagnosticDialog.close();if(!intent)return;if(accept&&validDiagnosticIntent(intent)){commitSelection(intent.target);entity.focus();}else if(intent.origin.isConnected)intent.origin.focus();}
type HistoryIntent = { owner: Model; source: Model["source"]; view: Preview | undefined; edit: object; selected: string; generation: number; draftEpoch: number; textEpoch: number; draft: DiagnosticDraftSnapshot; documentText: string; kind: "undoing" | "redoing"; origin: HTMLButtonElement };
let historyIntent: HistoryIntent | undefined;
type OpeningDraftIntent = { owner: Model; source: Model["source"]; view: Preview | undefined; edit: object; selected: string; generation: number; draftEpoch: number; textEpoch: number; draft: DiagnosticDraftSnapshot; documentText: string; language: typeof locale; origin: HTMLButtonElement };
let openingDraftIntent: OpeningDraftIntent | undefined, resumingOpening = false;
function capturedNavigationChange(event:Event,target:HTMLElement):boolean {
  if(event.type!=="change"||!diagnosticDialog.open)return false;
  const intent=openingDraftIntent??historyIntent??earlierIntent??propertyIntent??fieldIntent??ordinaryIntent??diagnosticIntent;
  if(!intent||intent.draftEpoch!==diagnosticDraftEpoch)return false;
  const row=intent.draft.controls.find(control=>control.node===target);
  return !!row&&row.value===row.node.value&&
    row.checked===(row.node instanceof HTMLInputElement&&row.node.checked)&&
    row.bad===(row.node instanceof HTMLInputElement&&row.node.validity.badInput);
}
diagnosticKeep.onclick=()=>settleSelectionIntent(false);diagnosticDiscard.onclick=()=>settleSelectionIntent(true);diagnosticDialog.oncancel=event=>{event.preventDefault();settleSelectionIntent(false);};diagnosticDialog.onclose=()=>{if(diagnosticDialog.open)return;const intent=openingDraftIntent??historyIntent??earlierIntent??propertyIntent??fieldIntent??ordinaryIntent??diagnosticIntent;openingDraftIntent=undefined;historyIntent=undefined;earlierIntent=undefined;propertyIntent=undefined;fieldIntent=undefined;ordinaryIntent=undefined;diagnosticIntent=undefined;if(intent?.origin.isConnected)intent.origin.focus();};
function navigateDiagnostic(owner:Model,view:Preview,edit:object,target:string,origin:HTMLButtonElement):void {
 if(!locale||diagnosticDialog.open)return;const draft=captureDiagnosticDraft();if(!draft){setStatus("findingDraftLimit");return;}const intent={owner,view,edit,selected:entity.value,generation:pickGeneration,draftEpoch:diagnosticDraftEpoch,draft,target,origin};
 if(!validDiagnosticIntent(intent)){setStatus("findingStale");return;}if(target===entity.value){entity.focus();return;}
 if(!diagnosticDraftPending(owner)){diagnosticIntent=intent;settleDiagnosticIntent(true);return;}
 const text=labels[locale];diagnosticMessage.textContent=text.findingDirty;diagnosticKeep.textContent=text.findingKeep;diagnosticDiscard.textContent=text.findingDiscard;diagnosticIntent=intent;diagnosticDialog.showModal();diagnosticKeep.focus();
}
type OrdinaryIntent={owner:Model;view:Preview|undefined;edit:object;selected:string;generation:number;draftEpoch:number;draft:DiagnosticDraftSnapshot;target:string;origin:HTMLElement;fresh:()=>boolean};
let ordinaryIntent:OrdinaryIntent|undefined;
function validOrdinaryIntent(i:OrdinaryIntent):boolean {const draft=captureDiagnosticDraft();return i.origin.isConnected&&model===i.owner&&(i.owner.typePreview?.view??placedPreview(i.owner))===i.view&&editIdentity===i.edit&&entity.value===i.selected&&committedEntity===i.selected&&pickGeneration===i.generation&&diagnosticDraftEpoch===i.draftEpoch&&!!draft&&sameDiagnosticDraft(i.draft,draft)&&!entity.disabled&&i.owner.entities.has(i.target)&&!replaceModel.open&&!draftChooser.open&&!recoveryPanel.isOpen()&&i.fresh();}
function settleSelectionIntent(accept:boolean):void {if(openingDraftIntent){settleOpeningDraft(accept);return;}if(historyIntent){settleHistoryIntent(accept);return;}if(earlierIntent){settleEarlierIntent(accept);return;}if(propertyIntent){settlePropertyIntent(accept);return;}if(fieldIntent){settleFieldIntent(accept);return;}if(!ordinaryIntent){settleDiagnosticIntent(accept);return;}const i=ordinaryIntent;ordinaryIntent=undefined;if(diagnosticDialog.open)diagnosticDialog.close();if(accept&&validOrdinaryIntent(i)){commitSelection(i.target);entity.focus();}else if(i.origin.isConnected)i.origin.focus();}
function requestOrdinarySelection(target:string,origin:HTMLElement,fresh:()=>boolean):void {const owner=model;if(!locale||!owner||diagnosticDialog.open||target===committedEntity||!owner.entities.has(target))return;const draft=captureDiagnosticDraft();if(!draft){setStatus("findingDraftLimit");return;}const i:OrdinaryIntent={owner,view:owner.typePreview?.view??placedPreview(owner),edit:editIdentity,selected:committedEntity,generation:pickGeneration,draftEpoch:diagnosticDraftEpoch,draft,target,origin,fresh};if(!validOrdinaryIntent(i)){setStatus("findingStale");return;}ordinaryIntent=i;if(!diagnosticDraftPending(owner)){settleSelectionIntent(true);return;}const text=labels[locale];diagnosticMessage.textContent=text.findingDirty;diagnosticKeep.textContent=text.findingKeep;diagnosticDiscard.textContent=text.findingDiscard;diagnosticDialog.showModal();diagnosticKeep.focus();}
type FieldIntent={owner:Model;view:Preview|undefined;edit:object;selected:string;generation:number;draftEpoch:number;draft:DiagnosticDraftSnapshot;previous:string;target:string;origin:HTMLSelectElement};
let fieldIntent:FieldIntent|undefined,committedField="";
function validFieldIntent(i:FieldIntent):boolean {const draft=captureDiagnosticDraft();return i.origin.isConnected&&model===i.owner&&(i.owner.typePreview?.view??placedPreview(i.owner))===i.view&&editIdentity===i.edit&&entity.value===i.selected&&committedEntity===i.selected&&pickGeneration===i.generation&&diagnosticDraftEpoch===i.draftEpoch&&!!draft&&sameDiagnosticDraft(i.draft,draft)&&field.value===i.previous&&committedField===i.previous&&!entity.disabled&&!field.disabled&&i.owner.entities.get(i.selected)?.fields.has(i.target as TextField)===true&&!replaceModel.open&&!draftChooser.open&&!recoveryPanel.isOpen();}
function settleFieldIntent(accept:boolean):void {const i=fieldIntent;fieldIntent=undefined;if(diagnosticDialog.open)diagnosticDialog.close();if(!i)return;if(accept&&validFieldIntent(i)){field.value=i.target;readField();}if(i.origin.isConnected)i.origin.focus();}
function requestField(target:string):void {const owner=model;if(!locale||!owner||diagnosticDialog.open||target===committedField||!owner.entities.get(committedEntity)?.fields.has(target as TextField))return;const draft=captureDiagnosticDraft();if(!draft){setStatus("fieldDraftLimit");return;}const i:FieldIntent={owner,view:owner.typePreview?.view??placedPreview(owner),edit:editIdentity,selected:committedEntity,generation:pickGeneration,draftEpoch:diagnosticDraftEpoch,draft,previous:committedField,target,origin:field};if(!validFieldIntent(i)){setStatus("findingStale");return;}fieldIntent=i;if(name.value===loadedTextField){settleFieldIntent(true);return;}const text=labels[locale];diagnosticMessage.textContent=text.fieldDirty;diagnosticKeep.textContent=text.findingKeep;diagnosticDiscard.textContent=text.findingDiscard;diagnosticDialog.showModal();diagnosticKeep.focus();}
type PropertyIntent={owner:Model;view:Preview|undefined;edit:object;selected:string;generation:number;draftEpoch:number;draft:DiagnosticDraftSnapshot;previous:string;page:number;target:string|number;origin:HTMLElement};
let propertyIntent:PropertyIntent|undefined,committedProperty="";
function validPropertyIntent(i:PropertyIntent):boolean {const draft=captureDiagnosticDraft(),rows=i.owner.propertiesByProduct.get(i.selected)??[];return i.origin.isConnected&&model===i.owner&&(i.owner.typePreview?.view??placedPreview(i.owner))===i.view&&editIdentity===i.edit&&entity.value===i.selected&&committedEntity===i.selected&&pickGeneration===i.generation&&diagnosticDraftEpoch===i.draftEpoch&&!!draft&&sameDiagnosticDraft(i.draft,draft)&&propertySelector.value===i.previous&&committedProperty===i.previous&&propertyPage===i.page&&!entity.disabled&&!propertySelector.disabled&&i.owner.source.edition==="IFC4X3_ADD2"&&(typeof i.target==="number"?i.target>=0&&i.target*entityPageSize<rows.length:rows.some(row=>String(row.id)===i.target))&&!replaceModel.open&&!draftChooser.open&&!recoveryPanel.isOpen();}
function settlePropertyIntent(accept: boolean): void {
  const intent = propertyIntent;
  propertyIntent = undefined;
  if (diagnosticDialog.open) diagnosticDialog.close();
  if (!intent) return;
  const { origin, target } = intent;
  if (accept && validPropertyIntent(intent)) {
    if (typeof target === "number") {
      propertyPage = target;
      showProperties();
      if (origin instanceof HTMLButtonElement && origin.disabled) {
        propertySelector.focus();
        return;
      }
    } else {
      propertySelector.value = target;
      readProperty();
    }
  }
  if (origin.isConnected) origin.focus();
}
function requestProperty(target:string|number,origin:HTMLElement):void {const owner=model;if(!locale||!owner||diagnosticDialog.open||typeof target==="string"&&target===committedProperty||typeof target==="number"&&target===propertyPage)return;const draft=captureDiagnosticDraft();if(!draft){setStatus("propertyDraftLimit");return;}const i:PropertyIntent={owner,view:owner.typePreview?.view??placedPreview(owner),edit:editIdentity,selected:committedEntity,generation:pickGeneration,draftEpoch:diagnosticDraftEpoch,draft,previous:committedProperty,page:propertyPage,target,origin};if(!validPropertyIntent(i)){setStatus("findingStale");return;}propertyIntent=i;const property=selectedProperty();if(!property||!propertyDraftChanged(property)){settlePropertyIntent(true);return;}const text=labels[locale];diagnosticMessage.textContent=text.propertyDirty;diagnosticKeep.textContent=text.findingKeep;diagnosticDiscard.textContent=text.findingDiscard;diagnosticDialog.showModal();diagnosticKeep.focus();}
type EarlierIntent={owner:Model;view:Preview|undefined;edit:object;selected:string;generation:number;draftEpoch:number;draft:DiagnosticDraftSnapshot;origin:HTMLElement;fresh:()=>boolean;commit:()=>void};
let earlierIntent:EarlierIntent|undefined;
function validEarlierIntent(i:EarlierIntent):boolean {const draft=captureDiagnosticDraft();return i.origin.isConnected&&model===i.owner&&(i.owner.typePreview?.view??placedPreview(i.owner))===i.view&&editIdentity===i.edit&&entity.value===i.selected&&committedEntity===i.selected&&pickGeneration===i.generation&&diagnosticDraftEpoch===i.draftEpoch&&!!draft&&sameDiagnosticDraft(i.draft,draft)&&!entity.disabled&&i.owner.source.edition!=="IFC4X3_ADD2"&&!replaceModel.open&&!draftChooser.open&&!recoveryPanel.isOpen()&&i.fresh();}
function settleEarlierIntent(accept:boolean):void {const i=earlierIntent;earlierIntent=undefined;if(diagnosticDialog.open)diagnosticDialog.close();if(!i)return;if(accept&&validEarlierIntent(i))i.commit();if(i.origin.isConnected)i.origin.focus();}
function requestEarlierPropertySwitch(intent:EarlierPropertySwitch):void {const owner=model;if(!locale||!owner||diagnosticDialog.open)return;++pickGeneration;const draft=captureDiagnosticDraft();if(!draft){setStatus("propertyDraftLimit");return;}const i:EarlierIntent={owner,view:owner.typePreview?.view??placedPreview(owner),edit:editIdentity,selected:committedEntity,generation:pickGeneration,draftEpoch:diagnosticDraftEpoch,draft,...intent};if(!validEarlierIntent(i)){setStatus("findingStale");return;}earlierIntent=i;const text=labels[locale];diagnosticMessage.textContent=text.propertyDirty;diagnosticKeep.textContent=text.findingKeep;diagnosticDiscard.textContent=text.findingDiscard;diagnosticDialog.showModal();diagnosticKeep.focus();}
function showDiagnostics(view = model?.typePreview?.view ?? placedPreview(model)): void {
  if (findingView !== view) {
    findingView = view;
    findingPage = 0;
  }
  const entries = view?.findings ?? [];
  diagnostics.hidden = !entries.length;
  findingRows.replaceChildren();
  if (!locale || !entries.length) return;
  const text = labels[locale];
  findingSummary.textContent = text.findingTitle + " (" + entries.length + ")";
  if(view&&model&&!diagnosticOwners.has(view))diagnosticOwners.set(view,{model,edit:editIdentity});
  if (!diagnostics.open) return;
  const start = findingPage * findingsPerPage;
  const fragment = document.createDocumentFragment();
  for (const finding of entries.slice(start, start + findingsPerPage)) {
    const row = document.createElement("li"), description = document.createElement("span");
    const severity = finding.severity === "error" ? text.findingError : text.findingWarning;
    row.textContent = severity + " · " + finding.code;
    if(finding.entityIds.length)row.append(" · ");
    const owner=model,stamp=view?diagnosticOwners.get(view):undefined;
    for(const [index,id] of finding.entityIds.entries()){if(index)row.append(", ");const target=String(id);if(owner&&view&&stamp&&stamp.model===owner&&owner.entities.has(target)){const button=document.createElement("button");button.type="button";button.dataset.diagnosticId=target;button.textContent=text.findingInspect+" #"+target;button.disabled=entity.disabled||!!owner.isolation||!!owner.typePreview||stamp.edit!==editIdentity;button.onclick=()=>navigateDiagnostic(owner,view,stamp.edit,target,button);row.append(button);}else row.append("#"+target);}
    row.append(" ");
    description.lang = finding.code === "geometry.profile-orientation-recovered" || finding.code === "geometry.linear-placement-fallback" || finding.code === "geometry.advanced-declared-self-intersection" || finding.code === "geometry.advanced-2d-control-boundary" || finding.code === "geometry.advanced-2d-polyline-boundary" || finding.code === "geometry.open-space-profile" || finding.code === "geometry.preview" && finding.message === "sampled-composite-profile-preview" ? locale : "en";
    description.textContent = finding.code === "geometry.profile-orientation-recovered" ? text.findingProfileRecovery : finding.code === "geometry.linear-placement-fallback" ? text.findingLinearFallback : finding.code === "geometry.swept-preview" ? text.findingSweptPreview : finding.code === "geometry.advanced-declared-self-intersection" ? text.findingAdvancedSelf : finding.code === "geometry.advanced-2d-control-boundary" ? text.findingAdvanced2d : finding.code === "geometry.advanced-2d-polyline-boundary" ? text.findingAdvancedPolyline : finding.code === "geometry.open-space-profile" ? text.findingOpenSpace : finding.code === "geometry.preview" && finding.message === "sampled-composite-profile-preview" ? text.findingCompositeSample : finding.message;
    row.append(description);
    fragment.append(row);
  }
  findingRows.start = start + 1;
  findingRows.append(fragment);
  element("diagnostic-pages").hidden = entries.length <= findingsPerPage;
  findingPrevious.disabled = findingPage === 0;
  findingNext.disabled = start + findingsPerPage >= entries.length;
}

diagnostics.ontoggle = () => showDiagnostics();
findingPrevious.onclick = () => { findingPage--; showDiagnostics(); (findingPrevious.disabled ? findingSummary : findingPrevious).focus(); };
findingNext.onclick = () => { findingPage++; showDiagnostics(); (findingNext.disabled ? findingSummary : findingNext).focus(); };

function measurementDistance(first: readonly number[], second: readonly number[], scale: number | undefined): number | undefined {
 if (scale === undefined || !Number.isFinite(scale) || scale <= 0) return undefined;
 const source = Math.hypot(second[0]! - first[0]!, second[1]! - first[1]!, second[2]! - first[2]!);
 const distance = source * scale;
 return Number.isFinite(distance) && (source === 0 || distance > 0) ? distance : undefined;
}

function gridMeasurementAvailable(): boolean {
  const owner = model, axis = owner && activeAxis(owner);
  if (!owner || !axis) return false;
  for (const id of axis.gridBounds.keys()) {
    if (owner.entities.has(id) && axisProductVisible(owner, id)) return true;
  }
  return false;
}

function measurementAvailable(): boolean {
  return surfaceMeasurementAvailable() || gridMeasurementAvailable();
}

function surfaceMeasurementAvailable(): boolean {
  const scale = model?.source.edition === "IFC4X3_ADD2" ? 1 : model?.source.metresPerUnit;
  return scale !== undefined && Number.isFinite(scale) && scale > 0 && !!(model?.typePreview?.view ?? placedPreview(model))?.meshes.length;
}

function updateMeasurement(miss = false): void {
  const surfaces = surfaceMeasurementAvailable(), grids = gridMeasurementAvailable();
  const target = grids && (!surfaces || measureTarget.value === "grid") ? "grid" : "surface";
  if (measureTarget.value !== target) {
    measureTarget.value = target;
    measured = [];measureLastKind=undefined;keyboardPending=undefined;keyboardIssue=undefined;clearKeyboardVertex();
    pickGeneration++;
  }
  if(keyboardSelection&&!keyboardVertexValid())clearKeyboardVertex();
  measureTargetControl.hidden = !surfaces || !grids;
  measureTarget.disabled = !measuring || !!operation || measureTargetControl.hidden;
  const available = surfaces || grids;
  measure.disabled = !locale || !!operation || !available;
  const notice = locale && model && model.source.edition !== "IFC4X3_ADD2" && !model.typePreview &&
    !available && placedPreview(model)?.meshes.length ? labels[locale].measureUnverified : "";
  const grid = target === "grid", description = locale && grid ? labels[locale].measureGrid : notice;
  if (measureNotice.textContent !== description) {
    measureNotice.textContent = description;
    measureNotice.hidden = !description;
    if (description) measure.setAttribute("aria-describedby", measureNotice.id);
    else measure.removeAttribute("aria-describedby");
  }
  measure.setAttribute("aria-pressed", String(measuring));
  measureControls.hidden = !measuring;
  measureCenter.disabled = !measuring || !!operation;
  measureSnap.disabled = !measuring || !!operation || grid || wireframe || surfaceEdges;
  measureSnap.setAttribute("aria-pressed",String(snapEnabled));
  measureVertexPrevious.disabled=measureVertexNext.disabled=!inputSnapAvailable()||!surfaceMeasurementAvailable()||!!operation||grid||!!keyboardPending||!keyboardFrameReady();measureVertexUse.disabled=!keyboardVertexValid();
  measureClear.disabled = !measuring || !measured.length || !!operation;
  canvas.dataset.measure = String(measuring);
  const shortcuts = measuring ? (measureVertexNext.disabled ? "Enter Escape" : "Enter Escape V Shift+V") : null;
  if (canvas.getAttribute("aria-keyshortcuts") !== shortcuts) {
    if (shortcuts === null) canvas.removeAttribute("aria-keyshortcuts");
    else canvas.setAttribute("aria-keyshortcuts", shortcuts);
  }
  const measurementDescription = measuring ? "note measure-status measure-keyboard" : "note measure-status";
  if (canvas.getAttribute("aria-describedby") !== measurementDescription) canvas.setAttribute("aria-describedby", measurementDescription);
  if (!locale || !measuring) { measureStatus.textContent = ""; return; }
  const text = labels[locale];
  if(keyboardPending){measureStatus.textContent=text.measureVertexLoading;return;}if(keyboardIssue){measureStatus.textContent=keyboardIssue==="limited"?text.measureVertexLimited:text.measureVertexNone;return;}if(keyboardVertexValid()){const state=keyboardSelection!,vertex=state.vertices[state.index]!,scale=model?.source.edition==="IFC4X3_ADD2"?1:model?.source.metresPerUnit,format=new Intl.NumberFormat(locale,{maximumSignificantDigits:6,useGrouping:false}),coordinates=scale!==undefined&&Number.isFinite(scale)&&scale>0&&vertex.point.every(n=>Number.isFinite(n*scale)&&(n===0||n*scale!==0))?vertex.point.map((n,i)=>["X","Y","Z"][i]+" "+format.format(n*scale)+" m").join(", "):"";measureStatus.textContent=text.measureVertexReady+" "+(state.index+1)+" / "+state.vertices.length+(coordinates?" · "+coordinates:"")+" · "+text.measureVertexHint;return;}
  const first = measured[0], second = measured[1];
  if (!first || !second) {
    const next = first ? text.measureSecond : text.measureFirst;
    measureStatus.textContent = miss ? (grid?text.measureGridMiss:text.measureMiss) + " · " + next : next;
    if(measureLastKind)measureStatus.textContent=(measureLastKind==="vertex"?text.measureVertexSnapped:text.measureSnapFallback)+" · "+measureStatus.textContent;
    return;
  }
  const scale = model?.source.edition === "IFC4X3_ADD2" ? 1 : model?.source.metresPerUnit;
  const distance = measurementDistance(first, second, scale);
  measureStatus.textContent = distance !== undefined
    ? new Intl.NumberFormat(locale, { maximumSignificantDigits: 6, useGrouping: false }).format(distance) + " m"
    : text.measureRange;
  if(measureLastKind)measureStatus.textContent=(measureLastKind==="vertex"?text.measureVertexSnapped:text.measureSnapFallback)+" · "+measureStatus.textContent;
}

function resetMeasurement(close = false): void {
  if (close) {
    measuring = false;
    measureTarget.value = "surface";
  }
  measured = [];measureLastKind=undefined;clearKeyboardVertex();keyboardIssue=undefined;keyboardPending=undefined;
  pickGeneration++;
  updateMeasurement();
}

function updateControls(): void {
  refreshCapPanel();
  updateFrameFailure();
  refreshUnloadProtection();
  updateMeasurement();
  updateGridAxisControls();
  const opening = operation?.kind === "opening";
  const locked = !locale || (operation !== undefined && !opening);
  const selected = model?.entities.get(entity.value);
  const slot = selected?.fields.get(field.value as TextField);
  const source = model?.source;
  const history = source?.edition === "IFC4X3_ADD2" ? source.history : source?.session;
  const editable = !locked && !opening && (slot?.domain !== undefined || slot?.editable === true);
  const wallDepthVisible=isEarlierWallDepth(source?.edition,selected?.typeName);
const columnDepthVisible=source?.edition==="IFC4"&&selected?.typeName==="IFCCOLUMN";
const depthVisible=wallDepthVisible||columnDepthVisible;
const reviewedWall=model&&wallDepthVisible?wallDepthUnits.get(model):undefined;
const wallReady=reviewedWall!==undefined&&reviewedWall.product===committedEntity;
depthQuantityNote.hidden=!(wallReady&&wallDepthVisible&&source?.edition==="IFC4");
depthQuantityNote.textContent=locale==="de"?"Die Änderung aktualisiert auch die berechnete Höhe, Seitenflächen und Volumen.":"Applying depth also updates the derived height, side areas, and volumes.";

const columnSiScale=source?.edition==="IFC4"?source.declaredSiLength?.scale10:undefined;
const reviewedColumn=model&&columnDepthVisible?columnDepthUnits.get(model):undefined;
const confirmedColumn=reviewedColumn&&reviewedColumn.product===committedEntity&&source?.edition==="IFC4"&&reviewedColumn.revision===source.session.revision?reviewedColumn:undefined;
const inspectedColumnUnit=confirmedColumn?.unit;
const columnUnitReady=confirmedColumn?confirmedColumn.editScope!=="read-only":columnSiScale!==undefined&&selected?.columnDepthSimple===true;
const columnQuantities=confirmedColumn?.editScope==="quantities";
const verifiedDepthScope = columnDepthVisible && columnUnitReady || wallDepthVisible && wallReady;
const depthIsolation = verifiedDepthScope && !!model?.isolation;
const depthVisibility = verifiedDepthScope && !!model?.visibility;
columnUnitNote.hidden=!(depthIsolation||depthVisibility||columnDepthVisible&&!columnUnitReady||wallDepthVisible&&!wallReady);
columnUnitNote.textContent=depthIsolation?(locale==="de"?"Heben Sie die Isolation auf, um die Extrusionstiefe zu bearbeiten.":"Clear isolation to edit extrusion depth."):depthVisibility?(locale==="de"?`Wählen Sie „${labels.de.showHidden}“, um die Extrusionstiefe zu bearbeiten.`:`Choose “${labels.en.showHidden}” to edit extrusion depth.`):confirmedColumn?.editScope==="read-only"?(locale==="de"?"Die Tiefe kann abgelesen werden. Zugehörige Mengen und Eigenschaften erlauben hier keine sichere Änderung.":"The depth can be read. Attached quantities and properties prevent a safe edit."):(locale==="de"?"Lesen Sie die Tiefe ab, um die Projekteinheit und Bearbeitbarkeit zu prüfen.":"Read depth to verify the project unit and edit scope.");
if(columnQuantities){depthQuantityNote.hidden=false;depthQuantityNote.textContent=locale==="de"?"Die Änderung aktualisiert auch die Länge sowie das Brutto- und Nettovolumen.":"Applying depth also updates Length, GrossVolume, and NetVolume.";}
const depthDescriptions = [depthQuantityNote, columnUnitNote].filter(note => !note.hidden).map(note => note.id).join(" ");
if (depthDescriptions) depthInput.setAttribute("aria-describedby", depthDescriptions);
else depthInput.removeAttribute("aria-describedby");
  const depthRevision=source&&source.edition!=="IFC4X3_ADD2"?source.session.revision:undefined;const inspectionKey=depthVisible?String(committedEntity)+":"+String(depthRevision)+":"+String(pickGeneration)+":"+String(editIdentity):"";if(inspectionKey!==depthInspectionKey||depthInspectionSource!==source||depthInspectionView!==model?.placed||operation&&operation.kind!=="inspecting"){depthInspectionKey=inspectionKey;depthInspectionSource=source;depthInspectionView=model?.placed;depthInspectionValue=undefined}updateDepthInspection();depthInspect.hidden=depthInspection.hidden=!depthVisible;depthInspect.disabled=locked||opening||!depthVisible||!committedEntity||entity.value!==committedEntity||!model?.placed?.meshes.some(m=>String(m.productId)===committedEntity);depthInspect.textContent=locale==="de"?"Tiefe ablesen":"Read depth";depthLabel.hidden=depthInput.hidden=depthApply.hidden=!depthVisible;const depthReady=!!model&&!!source&&(columnDepthVisible&&columnUnitReady||wallDepthVisible&&wallReady)&&!!depthRevision&&!!model.placed&&entity.value===committedEntity&&!!committedEntity&&!model.visibility&&!model.isolation&&!model.typePreview&&!needsSelectedBody(model,committedEntity);depthInput.disabled=locked||opening||!depthVisible;depthApply.disabled=depthInput.disabled||!depthReady||!depthDraftValue();const inspectedWallUnit=wallReady?reviewedWall?.unit:undefined,depthUnit=inspectedWallUnit?depthLengthSymbol(inspectedWallUnit):inspectedColumnUnit?depthLengthSymbol(inspectedColumnUnit):columnSiScale!==undefined?depthUnitSymbol(columnSiScale):(locale==="de"?"Projekteinheit":"project unit");depthLabel.textContent=locale==="de"?`Extrusionstiefe (${depthUnit})`:`Extrusion depth (${depthUnit})`;depthApply.textContent=locale==="de"?"Tiefe übernehmen":"Apply depth";
  sample.disabled = locked;
  newEdition.disabled = locked;
  newDocument.disabled = locked || !isIfcEdition(newEdition.value);
  file.disabled = locked;
  save.disabled = locked || opening || !model;
  saveZip.disabled = save.disabled;
  updatePreviewDownload();
  entity.disabled = locked || opening || !entity.options.length;
  updateDiagnosticButtons();
  search.disabled = locked || opening || !model?.entities.size;
  searchPrevious.disabled = search.disabled || searchPending || entityPage === 0;
  searchNext.disabled = search.disabled || searchPending || (entityPage + 1) * entityPageSize >= matched.length;
  element("search-pages").hidden = matched.length <= entityPageSize;
  showSlabNavigation();
  updateSlabCut(selected?.typeName === "IFCSLAB" ? entity.value : undefined, locked || opening);
  field.disabled = locked || opening || !selected;
  name.disabled = !editable;
  apply.disabled = !editable;
  unset.disabled = !editable || !slot?.optional || slot.value === undefined;
  const unsetDraftPending = selectedProperty()?.kind === "unset" && propertySetType.value !== "";
  undo.disabled = locked || opening || !history?.canUndo || unsetDraftPending;
  redo.disabled = locked || opening || !history?.canRedo || unsetDraftPending;
  viewDirection.disabled = locked || opening || !model;
  if(axisCache&&(model!==axisCache.owner||model.source!==axisCache.source||editIdentity!==axisCache.edit||(model.source.history?.revision??0)!==axisCache.revision)){const redraw=axisOn;axisCache=undefined;axisOn=false;if(measuring&&!surfaceMeasurementAvailable())resetMeasurement(true);if(redraw)scheduleDraw();}
  if(directrixCache&&(model!==directrixCache.owner||model.source!==directrixCache.source||editIdentity!==directrixCache.edit||(model.source.history?.revision??0)!==directrixCache.revision||committedEntity!==directrixCache.selected||placedPreview(model)!==directrixCache.view)){const redraw=directrixOn;directrixCache=undefined;directrixOn=false;if(redraw)scheduleDraw();}
  const wireEligible=!!(model&&model.original.size<=250000&&model.source.edition==='IFC4X3_ADD2'&&!model.source.history&&/^\d+$/u.test(committedEntity)&&entity.value===committedEntity&&!model.typePreview&&!activeSection(model)&&!model.visibility&&!model.isolation&&model.placed.findings.some(f=>f.code==='geometry.unsupported-item'&&f.message.includes('IFCADVANCEDBREP')&&f.entityIds.some(id=>String(id)===committedEntity)));
  lowerWireButton.hidden=!wireEligible;lowerWireButton.disabled=locked||opening||!!lowerWireController;const wireView=model&&placedPreview(model),wireActive=!!(wireEligible&&model&&wireView&&directrixCache?.kind==='advanced-wire'&&directrixVisible(model,wireView,directrixCache));lowerWireButton.setAttribute('aria-pressed',String(wireActive));if(lowerWireMessage==='done'&&!wireActive)lowerWireMessage='idle';lowerWireStop.hidden=!lowerWireController||!wireEligible;lowerWireButton.textContent=locale==='de'?'Geprüfte Seitenränder anzeigen':'Show verified side boundaries';lowerWireStop.textContent=locale==='de'?'Abbrechen':'Cancel';
  const names=(key:'edgeId'|'faceId'|'surfaceId'|'startVertexId'|'curveId')=>lowerWireEvidence?.segments.map(segment=>'#'+segment[key]).join(', ')??'';
  if(!wireEligible){lowerWireController?.abort();lowerWireMessage='idle';lowerWireEvidence=undefined;lowerWireStatus.textContent='';}else lowerWireStatus.textContent=lowerWireMessage==='done'&&lowerWireEvidence?(locale==='de'?'Seitenränder '+names('edgeId')+'; Flächen '+names('faceId')+'; Oberflächen '+names('surfaceId')+'; Punkte '+names('startVertexId')+'; Körper #'+lowerWireEvidence.itemId+'. Kurven '+names('curveId')+' nicht eingebettet. Trimmung und Körper nicht geprüft; keine Abschlussfläche, nicht zum Messen.':'Side boundaries '+names('edgeId')+'; faces '+names('faceId')+'; surfaces '+names('surfaceId')+'; vertices '+names('startVertexId')+'; solid #'+lowerWireEvidence.itemId+'. Curves '+names('curveId')+' have no validated embedding. Trim and solid unvalidated; no cap fill, not for measurement.'):lowerWireMessage==='working'?(locale==='de'?'Seitenränder werden geprüft …':'Checking side boundaries …'):lowerWireMessage==='cancelled'?(locale==='de'?'Prüfung abgebrochen.':'Check cancelled.'):lowerWireMessage==='failed'?(locale==='de'?'Seitenränder für diese Quelle nicht verfügbar.':'Side boundaries unavailable for this source.') : '';
  const preparingDirectrix = operation?.kind === "directrixPreview";
  directrixToggle.disabled = locked && !preparingDirectrix || opening || !model || model.source.edition !== "IFC4X3_ADD2" ||
    selected?.typeName !== "IFCREINFORCINGBAR" || !!model.typePreview || !!activeSection(model) ||
    !placedPreview(model)?.meshes.length || !!model.visibility?.hidden.has(committedEntity) ||
    !!model.isolation && model.isolation.id !== committedEntity;
  if (preparingDirectrix && !directrixToggle.disabled) directrixToggle.setAttribute("aria-disabled", "true");
  else directrixToggle.removeAttribute("aria-disabled");
  directrixToggle.setAttribute('aria-pressed',String(directrixOn&&directrixCache?.kind!=='advanced-wire'));
  axisToggle.disabled=locked||opening||!model||model.source.edition!=="IFC4X3_ADD2"||!!model.typePreview||!!activeSection(model)||!referenceAxesAvailable(model);
  axisToggle.setAttribute("aria-pressed",String(axisOn));
  wireframeToggle.disabled = locked || opening || !(model?.typePreview?.view ?? placedPreview(model))?.meshes.length;
  wireframeToggle.setAttribute("aria-pressed", String(wireframe));
  surfaceEdgesToggle.disabled = wireframeToggle.disabled;
  surfaceEdgesToggle.setAttribute("aria-pressed", String(surfaceEdges));
  sectionControls.hidden = source?.edition !== "IFC4X3_ADD2" || !(model?.typePreview?.view ?? placedPreview(model))?.meshes.length;
  sectionEnabled.disabled = locked || opening || sectionControls.hidden;
  sectionAxis.disabled = sectionSide.disabled = sectionOffset.disabled = sectionEnabled.disabled || !sectionEnabled.checked;
  const hidden = model?.visibility?.hidden.has(entity.value) === true;
  const reloadBody=!!model&&selectedBodyOutdated(model,committedEntity);
  selectedPreviewButton.textContent=locale==="de"?(reloadBody?"Ausgewählten Körper neu laden":"Ausgewählten Körper laden"):locale==="en"?(reloadBody?"Reload selected body":"Load selected body"):"";
  selectedPreviewButton.hidden=!model||model.source.edition==="IFC4X3_ADD2"||!model.placed.limited||!needsSelectedBody(model,committedEntity);
  selectedPreviewButton.disabled=locked||opening||!model||model.source.edition==="IFC4X3_ADD2"||!model.source.session.canSelectedPreview||!committedEntity||!canLoadSelectedBodyInView(model,committedEntity);

  focusSelection.disabled = locked || opening || !model || !selectionBounds(model, entity.value);
  updateSectionFocusLabel();
  const canIsolate = (!hidden && (model?.productMeshes.has(entity.value) || selected?.typeName === "IFCGRID" && !!model && activeAxis(model)?.gridBounds.has(entity.value))) || model?.spatial?.childrenById.has(entity.value);
  isolate.disabled = locked || opening || !model || !!model.typePreview || (!model.isolation && !canIsolate);
  isolate.setAttribute("aria-pressed", String(!!model?.isolation));
  hideSelection.disabled = locked || opening || !model || !!model.typePreview || !!model.isolation || !(hidden || model.productMeshes.has(entity.value) || selected?.typeName === "IFCGRID");
  hideSelection.setAttribute("aria-pressed", String(hidden));
  if (locale) hideSelection.textContent = labels[locale][hidden ? "showSelection" : "hideSelection"];
  showHidden.hidden = !model?.visibility || !!model.typePreview;
  showHidden.disabled = locked || opening || !!model?.isolation;
  const retryableOpening = model?.placed.findings.some(finding => finding.code === "geometry.opening-subtraction" && (finding.message.includes("boolean-work-limit") || finding.message.includes("shared Boolean work grant is exhausted")));
  const openingLimit = (model?.openingWork ?? 0) >= 32_000_000;
  refineOpenings.hidden = source?.edition !== "IFC4X3_ADD2" || !!model?.typePreview || !retryableOpening;
  refineOpenings.disabled = locked || opening || openingLimit;
  if (locale) refineOpenings.textContent = openingLimit
    ? locale === "de" ? "Grenze der Öffnungsvorschau erreicht" : "Opening preview limit reached"
    : labels[locale].refineOpenings;
  if (locale) isolate.textContent = labels[locale][model?.isolation ? "showAll" : "isolate"];
  typePreviewButton.hidden = selected?.typeProduct !== true;
  typePreviewButton.disabled = locked || opening;
  if (locale) typePreviewButton.textContent = labels[locale][model?.typePreview ? "typeClose" : "typeOpen"];
  metadata.hidden = model?.fileName === undefined;
  documentName.disabled = locked || opening || metadata.hidden;
  documentApply.disabled = documentName.disabled;
  const extrusion = model?.extrusionByProduct.get(entity.value);
  const placement = model?.placementByProduct.get(entity.value);
  const station=model?.stationByProduct.get(entity.value),disk=model?.diskByProduct.get(entity.value);
  geometryGroup.hidden = source?.edition !== "IFC4X3_ADD2" || !!model?.typePreview || !model?.productMeshes.has(entity.value);
  inspectGeometry.disabled = locked || opening;
  diskForm.hidden=!disk;diskRadius.disabled=diskApply.disabled=locked||opening||!disk;
  if(locale){element("disk-radius-label").textContent=locale==="de"?"Außenradius (Modelleinheiten)":"Outer radius (model units)";diskApply.textContent=locale==="de"?"Radius übernehmen":"Apply radius";}
  stationForm.hidden=!station;
  stationStart.disabled=stationEnd.disabled=stationApply.disabled=locked||opening||!station;
  if(station){stationStart.max=stationEnd.max=String(station.length);}
  if(locale){element("station-start-label").textContent=locale==="de"?"Beginn (Modelleinheiten)":"Start (model units)";element("station-end-label").textContent=locale==="de"?"Ende (Modelleinheiten)":"End (model units)";stationApply.textContent=locale==="de"?"Stationen übernehmen":"Apply stations";}
  extrusionForm.hidden = !extrusion;
  extrusionDepth.disabled = locked || opening;
  extrusionApply.disabled = extrusionDepth.disabled;
  beamSectionFields.hidden = !extrusion?.section;
  beamSectionWidth.disabled = beamSectionHeight.disabled = extrusionDepth.disabled || beamSectionFields.hidden;
  element("round-radius-field").hidden = !extrusion?.roundColumn;
  roundRadius.disabled = extrusionDepth.disabled || !extrusion?.roundColumn;
  if (locale) {
    const text = labels[locale];
    const beam = selected?.typeName === "IFCBEAM", column = selected?.typeName === "IFCCOLUMN" && !!(extrusion?.section || extrusion?.roundColumn || extrusion?.hollowColumn), slab = selected?.typeName === "IFCSLAB" && !!extrusion?.section, wall = selected?.typeName === "IFCWALL" && !!extrusion?.section;
    element("beam-section-width-label").textContent = slab || wall ? (locale === "de" ? "Länge (Modelleinheiten)" : "Length (model units)") : column ? (locale === "de" ? "Breite (Modelleinheiten)" : "Width (model units)") : text.beamProfileWidth;
    element("beam-section-height-label").textContent = wall ? (locale === "de" ? "Dicke (Modelleinheiten)" : "Thickness (model units)") : slab ? (locale === "de" ? "Breite (Modelleinheiten)" : "Width (model units)") : column ? (locale === "de" ? "Tiefe (Modelleinheiten)" : "Depth (model units)") : text.beamProfileHeight;
    element("extrusion-label").textContent = wall ? (locale === "de" ? "Höhe (Modelleinheiten)" : "Height (model units)") : slab ? (locale === "de" ? "Dicke (Modelleinheiten)" : "Thickness (model units)") : column ? (locale === "de" ? "Höhe (Modelleinheiten)" : "Height (model units)") : beam ? text.beamLength : text.extrusionDepth;
    element("round-radius-label").textContent = locale === "de" ? "Radius (Modelleinheiten)" : "Radius (model units)";
    extrusionApply.textContent = extrusion?.section || extrusion?.roundColumn ? text.beamDimensionsApply : text.extrusionApply;
    geometryResult.textContent = extrusion === null && !station && !disk ? text.extrusionUnavailable :
      (beam || selected?.typeName === "IFCCOLUMN") && extrusion && !extrusion.section && !extrusion.roundColumn ? text.beamSectionUnavailable : "";
  }
  placementForm.hidden = !placement;
  for (const input of placementInput) input.disabled = extrusionDepth.disabled;
  placementApply.disabled = extrusionDepth.disabled;
  rotationForm.hidden = !placement;
  rotationDegrees.disabled = rotationApply.disabled = extrusionDepth.disabled;
  const openingSelected = source?.edition === "IFC4X3_ADD2" && !model?.typePreview && selected?.typeName === "IFCOPENINGELEMENT";
  const openingHostId = openingSelected ? model?.openingHosts?.get(entity.value) : undefined;
  const slabOpeningSelected = !!openingHostId && model?.entities.get(openingHostId)?.typeName === "IFCSLAB";
  const wallSelected = !geometryGroup.hidden && selected?.typeName === "IFCWALL";
  const nextOpeningOwner = openingSelected || wallSelected ? entity.value : undefined;
  const nextOpeningRevision = openingSelected ? source?.history?.revision ?? 0 : undefined;
  openingMode = slabOpeningSelected ? "slab" : openingSelected ? "edit" : wallSelected ? "create" : undefined;
  openingAuthoring.hidden = !openingMode;
  if (nextOpeningOwner !== openingOwner || nextOpeningRevision !== openingRevision) {
    openingOwner = nextOpeningOwner;
    openingRevision = nextOpeningRevision;
    openingRead = undefined;
    slabOpeningRead = undefined;
    slabRemoveForm.reset();
    openingForm.reset();
    openingFillingForm.reset();
    openingFilling.open = false;
    labelOpeningFilling();
    openingAuthoring.open = false;
  }
  openingForm.hidden = slabOpeningSelected || (openingSelected && !openingRead);
  showSlabOpening(slabOpeningSelected ? slabOpeningRead : undefined);
  slabRemoveForm.hidden = !slabOpeningSelected || slabOpeningRead?.shape !== "rectangle" ||
    (slabOpeningRead.predefinedType !== "OPENING" && slabOpeningRead.predefinedType !== "RECESS") || slabOpeningRead.placementKind !== "host-relative";
  slabRemoveConfirm.disabled = locked || opening || slabRemoveForm.hidden;
  slabRemoveButton.disabled = slabRemoveConfirm.disabled || !slabRemoveConfirm.checked;
  if (locale) { element("slab-remove-confirm-label").textContent = labels[locale].slabRemoveConfirm; slabRemoveButton.textContent = labels[locale].slabRemoveApply; }
  openingFields.disabled = locked || opening || !openingOwner || openingForm.hidden;
  const filling = openingSelected ? openingRead?.filling : undefined;
  openingLength.disabled = openingThickness.disabled = openingHeight.disabled = !!filling;
  openingNote.hidden = !openingSelected;
  openingFilling.hidden = !openingSelected || !openingRead || !!filling;
  openingFillingFields.disabled = openingFields.disabled || openingFilling.hidden;
  if (locale) {
    const text = labels[locale];
    openingTitle.textContent = slabOpeningSelected ? text.slabOpeningInspect : filling ? text.filledOpeningMove : openingSelected ? text.openingEdit : text.openingCreate;
    openingApply.textContent = filling ? text.filledOpeningApply : openingSelected ? text.openingEditApply : text.openingCreate;
    const fillingLabel = filling && (filling.kind === "door" ? text.fillDoor : text.fillWindow);
    const note = openingRead ? text.openingEditHost + " #" + openingRead.hostId + (filling ? " · " + fillingLabel + " #" + filling.id + " " + text.includedFilling : "")
      : openingRead === null ? text.openingEditUnsupported : operation?.kind === "inspecting" ? text.inspecting : text.openingEditRetry;
    const status = slabOpeningSelected
      ? slabOpeningRead ? "" : slabOpeningRead === null ? text.slabOpeningUnsupported : operation?.kind === "inspecting" ? text.inspecting : ""
      : note;
    if (openingNote.textContent !== status) openingNote.textContent = status;
  }
  const fillingSelected = source?.edition === "IFC4X3_ADD2" && !model?.typePreview &&
    (selected?.typeName === "IFCWINDOW" || selected?.typeName === "IFCDOOR");
  const nextFillingOwner = fillingSelected ? entity.value : undefined;
  const nextFillingRevision = fillingSelected ? source.history?.revision ?? 0 : undefined;
  if (fillingDepthOwner !== nextFillingOwner || fillingDepthRevision !== nextFillingRevision) {
    fillingDepthOwner = nextFillingOwner;
    fillingDepthRevision = nextFillingRevision;
    fillingDepthRead = undefined;
    fillingDepthForm.reset();
    fillingDepth.open = false;
  }
  fillingDepth.hidden = !fillingSelected;
  fillingDepthForm.hidden = !fillingDepthRead;
  fillingDepthFields.disabled = locked || opening || !fillingDepthRead;
  if (locale) {
    const text = labels[locale];
    fillingDepthTitle.textContent = text.fillingDepthEdit;
    fillingDepthLabel.textContent = selected?.typeName === "IFCWINDOW" ? text.windowDepth : text.doorDepth;
    fillingDepthApply.textContent = text.fillingDepthApply;
    const note = fillingDepthRead ? text.fillingDepthOpening + " #" + fillingDepthRead.openingId
      : fillingDepthRead === null ? text.fillingDepthUnavailable : operation?.kind === "inspecting" ? text.inspecting : "";
    if (fillingDepthNote.textContent !== note) fillingDepthNote.textContent = note;
  }
  duplicateWall.hidden = geometryGroup.hidden || (selected?.typeName !== "IFCWALL" && selected?.typeName !== "IFCBEAM" && selected?.typeName !== "IFCCOLUMN" && selected?.typeName !== "IFCSLAB");
  if (locale) { const label = selected?.typeName === "IFCSLAB" ? labels[locale].duplicateSlab : selected?.typeName === "IFCCOLUMN" ? labels[locale].duplicateColumn : selected?.typeName === "IFCBEAM" ? labels[locale].duplicateBeam : labels[locale].duplicateWall; element("duplicate-wall-title").textContent = label; duplicateApply.textContent = label; }
  duplicateX.disabled = duplicateY.disabled = duplicateApply.disabled = extrusionDepth.disabled;
  deleteOccurrence.hidden = source?.edition !== "IFC4X3_ADD2" || !selected || !ifcIsSubtype(selected.typeName, "IFCELEMENT");
  deleteApply.disabled = locked || opening || deleteOccurrence.hidden;
  placementResult.hidden = placement !== null;
  placementResult.textContent = locale && placement === null ? labels[locale].placementUnavailable : "";
  spatialBrowser.hidden = source === undefined;
  spatialOpen.disabled = locked || opening;
  spatialUp.disabled = spatialOpen.disabled || spatialParent === "";
  spatialPrevious.disabled = spatialOpen.disabled || spatialPage === 0;
  const spatialCount = model?.spatial?.childrenById.get(spatialParent)?.length ?? 0;
  spatialNext.disabled = spatialOpen.disabled || (spatialPage + 1) * spatialPageSize >= spatialCount;
  for (const button of spatialRows.querySelectorAll("button")) {
    button.disabled = spatialOpen.disabled;
    if (button.dataset.spatialSelect === entity.value) button.setAttribute("aria-current", "true");
    else button.removeAttribute("aria-current");
  }
  const hasStoreys = !!model?.prismStoreys?.length;
  wallAuthoring.hidden = model?.prismStoreys === undefined;
  prismStoreyField.hidden = !hasStoreys;
  prismStorey.disabled = !hasStoreys || locked || opening;
  prismKind.disabled = locked || opening;
  wallCreate.disabled = wallAuthoring.hidden || prismKind.disabled || (hasStoreys && !prismStorey.value);
  draftSave.disabled = locked || opening || !model;
  draftResume.disabled = locked;
  recoveryPanel.setLocked(locked || opening);
  draftCopy.disabled = locked || opening || !model;
  const properties = model?.propertiesByProduct.get(entity.value);
  const property = selectedProperty();
  propertyGroup.hidden = source?.edition !== "IFC4X3_ADD2" || !selected;
  propertyCreate.hidden = propertyGroup.hidden || !selected || !ifcIsSubtype(selected.typeName, "IFCOBJECT");
  propertyCreateFields.disabled = locked || opening;
  const createLogical = propertyCreateType.value === "IFCLOGICAL";
  const createChoice = createLogical || propertyCreateType.value === "IFCBOOLEAN";
  const createText = propertyCreateType.value === "IFCTEXT";
  element("create-property-value-field").hidden = createChoice || createText;
  element("create-property-boolean-field").hidden = !createChoice;
  element("create-property-text-field").hidden = !createText;
  propertyCreateValue.disabled = createChoice || createText;
  propertyCreateText.disabled = !createText;
  if (propertyCreateType.value === "IFCIDENTIFIER") propertyCreateValue.removeAttribute("maxlength");
  else propertyCreateValue.maxLength = 255;
  propertyCreateChoice.disabled = !createChoice;
  propertyCreateUnknown.hidden = !createLogical;
  propertyCreateUnknown.disabled = !createLogical;
  propertyCreateValue.inputMode = propertyCreateType.value === "IFCREAL" ? "decimal" : propertyCreateType.value === "IFCINTEGER" ? "numeric" : "text";
  propertyCreateApply.disabled = propertyCreateFields.disabled || !propertyCreateType.value;
  const materialKey = model && source?.edition === "IFC4X3_ADD2" && selected && ifcIsSubtype(selected.typeName, "IFCOBJECTDEFINITION")
    ? { model, selected: String(selected.id), revision: source.history?.revision ?? 0, selectionIsType: ifcIsSubtype(selected.typeName, "IFCTYPEOBJECT") } : model && source?.edition==="IFC2X3" && selected ? {model,selected:String(selected.id),revision:editIdentity,selectionIsType:false}: model && source?.edition==="IFC4" && (selected?.materialType||selected?.materialOccurrence) ? {model,selected:String(selected.id),revision:editIdentity,selectionIsType:!!selected.materialType}:undefined;
  materials.update({ language: locale, key: materialKey, locked: locked || opening });
  inspectProperties.disabled = locked || opening;
  propertyForm.hidden = !properties?.length;
  propertySelector.disabled = locked || opening;
  const typeSource = property?.typeOwner === undefined ? "" : String(property.typeOwner);
  propertyTypeOpen.hidden = !locale || !typeSource || typeSource === entity.value || !model?.entities.has(typeSource);
  propertyTypeOpen.disabled = locked || opening;
  if (!propertyTypeOpen.hidden && locale) propertyTypeOpen.textContent = labels[locale].propertyTypeOpen + " #" + typeSource;
  const propertyLocked = locked || opening || !property || property.shared || property.formula !== undefined;
  const choosing = property?.kind === "unset";
  const chosenKind = choosing ? unsetKinds[propertySetType.value] : property?.kind;
  const numeric = chosenKind === "real" || chosenKind === "integer";
  element("property-set-type-field").hidden = !choosing;
  propertySetType.disabled = propertyLocked || property?.unit !== undefined;
  propertyUnset.hidden = !property || property.quantity || choosing || property.shared || property.unit !== undefined;
  propertyUnset.disabled = propertyLocked;
  if (locale) {
    element("property-set-type-label").textContent = labels[locale].propertyType;
    element("property-set-type-prompt").textContent = labels[locale].emptyField;
    propertyUnset.textContent = labels[locale].unset;
  }
  element("property-text-field").hidden = chosenKind !== "text";
  element("property-number-field").hidden = !numeric;
  element("property-boolean-field").hidden = chosenKind !== "boolean";
  propertyNumber.inputMode = chosenKind === "integer" ? "numeric" : "decimal";
  propertyValue.readOnly = propertyLocked;
  propertyNumber.readOnly = propertyLocked;
  propertyBoolean.disabled = propertyLocked;
  const logical = (choosing ? propertySetType.value : property?.type) === "IFCLOGICAL";
  propertyUnknown.hidden = !logical;
  propertyUnknown.disabled = !logical;
  propertyApply.disabled = propertyLocked || (choosing && (!unsetKinds[propertySetType.value] || property?.unit !== undefined));
  propertyType.textContent = property
    ? [property.type, property.unit === undefined ? undefined : "#" + property.unit, property.unitLabel].filter(Boolean).join(" · ")
    : "";
  element("property-pages").hidden = !properties || properties.length <= entityPageSize;
  propertyPrevious.disabled = locked || opening || propertyPage === 0;
  propertyNext.disabled = locked || opening || !properties || (propertyPage + 1) * entityPageSize >= properties.length;
  propertyStatus.textContent = locale
    ? (property?.formula !== undefined ? labels[locale].quantityFormula + " · " + property.formula
      : property?.shared ? labels[locale].propertyShared : property?.kind === "unset" && property.unit !== undefined ? (locale === "de" ? "Wert mit expliziter Einheit nicht bearbeitbar" : "Value with an explicit unit cannot be edited") : property?.kind === "unset" ? (propertySetType.value ? (locale === "de" ? "Auswahl übernehmen oder zurücksetzen, um den Verlauf zu ändern" : "Apply or clear the choice to change history") : labels[locale].emptyField) : properties?.length === 0 ? labels[locale].propertyEmpty : "")
    : "";
  cancel.disabled = !operation;
  retryImport.hidden=!retryImportRead;retryImport.disabled=!!operation;retryImport.textContent=locale==="de"?"Import erneut versuchen":"Retry import";
  const propertyProduct=selected?entity.value:"";
  if(propertySelectionModel!==model||propertySelectionProduct!==propertyProduct){
   propertySelectionModel=model;propertySelectionProduct=propertyProduct;propertySelectionToken={};
  }
  earlierProperties.update(model&&source&&source.edition!=="IFC4X3_ADD2"&&selected?
   {model,session:source.session,selection:propertySelectionToken,product:selected.id}:undefined,locale,locked||opening);
}

function propertyDraftChanged(property: ScalarProperty): boolean {
  if (property.kind === "unset") return propertySetType.value !== "";
  if (property.kind === "text") return propertyValue.value !== property.value.replace(/\r\n?/gu, "\n");
  if (property.kind === "boolean") return propertyBoolean.value !== property.value;
  return propertyNumber.validity.badInput || propertyNumber.value !== property.value;
}

function selectedProperty(): ScalarProperty | undefined {
  if(model?.source.edition!=="IFC4X3_ADD2")return undefined;
  const id = propertySelector.value;
  return /^\d+$/u.test(id) ? model.propertyById.get(BigInt(id)) : undefined;
}

function reflectProperty(property: ScalarProperty | undefined): void {
  propertyNumberLocale = undefined;
  const value = property?.value ?? "";
  propertyValue.value = property?.kind === "text" ? value : "";
  propertyNumber.value = property?.kind === "integer" || property?.kind === "real" ? value : "";
  propertyBoolean.value = property?.kind === "boolean" ? value : "";
}

function readProperty(): void {
  if(model?.source.edition!=="IFC4X3_ADD2")return;
  committedProperty=propertySelector.value;
  propertySetType.value = "";
  reflectProperty(selectedProperty());
  updateControls();
}

function propertyLabel(row: ScalarProperty): string {
  const name = model?.entities.get(String(row.setId))?.fields.get("name");
  const setName = name ? name.value ?? "#" + row.setId : row.setName;
  const origin = row.typeOwner !== undefined && locale ? " · " + labels[locale].propertyTypeOrigin + " #" + row.typeOwner : "";
  return setName + " · " + row.name + origin;
}

function showProperties(prefer?: string): void {
  if(model?.source.edition!=="IFC4X3_ADD2")return;
  const rows = model?.propertiesByProduct.get(entity.value) ?? [];
  const found = prefer === undefined ? -1 : rows.findIndex(row => String(row.id) === prefer);
  if (found >= 0) propertyPage = Math.floor(found / entityPageSize);
  const start = propertyPage * entityPageSize;
  const options = rows.slice(start, start + entityPageSize).map(row => {
    model?.propertyById.set(row.id, row);
    return new Option(propertyLabel(row), String(row.id));
  });
  propertySelector.replaceChildren(...options);
  if (found >= 0) propertySelector.value = prefer!;
  readProperty();
}

propertyTypeOpen.onclick = () => {
  const owner = model, row = selectedProperty();
  if (!owner || row?.typeOwner === undefined || propertyTypeOpen.hidden) return;
  requestNavigationSelection(String(row.typeOwner), propertyTypeOpen, () => model === owner && selectedProperty() === row && !propertyTypeOpen.hidden);
};

propertySelector.onchange = () => {if(model?.source.edition!=="IFC4X3_ADD2")return;const target=propertySelector.value;propertySelector.value=committedProperty;++pickGeneration;requestProperty(target,propertySelector);};
propertyPrevious.onclick = () => {if(model?.source.edition!=="IFC4X3_ADD2")return;++pickGeneration;requestProperty(propertyPage-1,propertyPrevious);};
propertyNext.onclick = () => {if(model?.source.edition!=="IFC4X3_ADD2")return;++pickGeneration;requestProperty(propertyPage+1,propertyNext);};

function readField(): void {
  committedField=field.value;
  const key = field.value as TextField;
  const slot = model?.entities.get(entity.value)?.fields.get(key);
  if (locale) {
    element("namelabel").textContent = labels[locale][key] ?? labels[locale].name;
    name.placeholder = slot && slot.value === undefined ? labels[locale].emptyField : "";
  }
  name.rows = key === "description" ? 3 : 1;
  name.value = slot?.value ?? "";
  loadedTextField = name.value;
  refreshUnloadProtection();
  updateControls();
}

let globalIdGeneration = 0;
const globalIdValue = element<HTMLInputElement>("global-id-value");
const globalIdCopy = element<HTMLButtonElement>("global-id-copy");
const globalIdStatus = element("global-id-status");
const globalIdText = () => locale === "de" ? { label: "GlobalId", copy: "GlobalId kopieren", copied: "GlobalId kopiert", fallback: "Kopieren fehlgeschlagen. GlobalId ist zum manuellen Kopieren ausgewählt.", absent: "Keine gültige GlobalId" } : { label: "GlobalId", copy: "Copy GlobalId", copied: "GlobalId copied", fallback: "Copy failed. GlobalId selected for manual copying.", absent: "No valid GlobalId" };
globalIdCopy.onclick = async () => {
  const value = globalIdValue.value, selected = entity.value, generation = ++globalIdGeneration;
  if (!value) return;
  try {
    await navigator.clipboard.writeText(value);
    if (generation === globalIdGeneration && entity.value === selected && globalIdValue.value === value) globalIdStatus.textContent = globalIdText().copied;
  } catch {
    if (generation !== globalIdGeneration || entity.value !== selected || globalIdValue.value !== value) return;
    globalIdValue.focus(); globalIdValue.select();
    globalIdStatus.textContent = globalIdText().fallback;
  }
};

function readEntity(resetField = false, preferredProperty?: string, preserveStation = false, preserveDisk = false): void {
  if (!locale) return;
  committedEntity = entity.value;
  resetCapPanel();
  if (entity.value !== propertyCreateOwner) {
    propertyCreateOwner = entity.value;
    deleteOccurrence.open = false;
    propertyCreateForm.reset();
    propertyCreate.open = false;
  }
  const selected = model?.entities.get(entity.value);
  globalIdGeneration++;
  const idText = globalIdText();
  element("global-id-label").textContent = idText.label;
  globalIdCopy.textContent = idText.copy;
  globalIdValue.value = selected?.globalId ?? "";
  globalIdValue.placeholder = idText.absent;
  globalIdCopy.disabled = !selected?.globalId;
  globalIdStatus.textContent = "";
  const preferred = resetField ? "name" : field.value as TextField;
  const text = labels[locale];
  const options = [];
  for (const key of selected?.fields.keys() ?? []) options.push(new Option(text[key], key));
  field.replaceChildren(...options);
  if (selected?.fields.has(preferred)) field.value = preferred;
  readField();
  propertyPage = 0;
  showProperties(preferredProperty);
  const extrusion = model?.extrusionByProduct.get(entity.value);
  extrusionDepth.value = extrusion ? String(extrusion.value) : "";
  reflectBeamSection(extrusion?.section);
  roundRadius.value = extrusion?.roundColumn ? String(extrusion.roundColumn.radius.value) : "";
  const station=model?.stationByProduct.get(entity.value),disk=model?.diskByProduct.get(entity.value);
  if(!preserveDisk){diskRadius.value=disk?String(disk.radius):"";diskRadius.setCustomValidity("");}
  if(!preserveStation){stationStart.value=station?String(station.stations[0].value):"";stationEnd.value=station?String(station.stations[1].value):"";stationStart.setCustomValidity("");stationEnd.setCustomValidity("");}
  reflectPlacement(model?.placementByProduct.get(entity.value));
  rotationDegrees.value = "";
}

function reflectBeamSection(section: BeamSection | undefined): void {
  beamSectionWidth.value = section ? String(section.width.value) : "";
  beamSectionHeight.value = section ? String(section.height.value) : "";
}

function reflectPlacement(placement: LocalPlacement | null | undefined): void {
  for (const [index, input] of placementInput.entries()) input.value = placement ? String(placement.coordinates[index]) : "";
}

function spatialNodeLabel(current: Model, id: string): string {
  const slot = current.entities.get(id);
  if (!slot) return "#" + id;
  const name = slot.fields.get("name")?.value;
  return "#" + id + " " + slot.typeName + (name ? " · " + name : "");
}

function showSpatialRows(): void {
  const current = model;
  const index = current?.spatial;
  if (!current || !index || !locale || spatialNavigation.hidden) return;
  const translations = labels[locale];
  if (spatialParent && !index.parentById.has(spatialParent)) {
    spatialParent = "";
    spatialPage = 0;
  }
  const page = index.childrenById.get(spatialParent) ?? [];
  spatialPage = Math.min(spatialPage, Math.max(0, Math.ceil(page.length / spatialPageSize) - 1));
  const start = spatialPage * spatialPageSize;
  const items = page.slice(start, start + spatialPageSize);
  spatialTitle.textContent = spatialParent ? spatialNodeLabel(current, spatialParent) : translations.spatialTitle;
  spatialPageStatus.textContent = items.length ? (start + 1) + "–" + (start + items.length) + " / " + page.length : translations.spatialEmpty;
  element("spatial-pages").hidden = page.length <= spatialPageSize;
  const rows = document.createDocumentFragment();
  for (const id of items) {
    const row = document.createElement("li");
    const pick = document.createElement("button");
    pick.type = "button";
    pick.dataset.spatialSelect = id;
    pick.textContent = spatialNodeLabel(current, id);
    row.append(pick);
    if (index.childrenById.has(id)) {
      const open = document.createElement("button");
      open.type = "button";
      open.dataset.spatialOpen = id;
      open.textContent = translations.spatialChildren;
      open.setAttribute("aria-label", translations.spatialChildren + " · " + pick.textContent);
      row.append(" ", open);
    }
    rows.append(row);
  }
  spatialRows.replaceChildren(rows);
  updateControls();
}

function visitSpatial(parent: string): void {
  spatialParent = parent;
  spatialPage = 0;
  showSpatialRows();
  spatialTitle.focus();
}

function setSpatialVisibility(visible: boolean): void {
  spatialNavigation.hidden = !visible;
  spatialOpen.setAttribute("aria-expanded", String(visible));
  if (visible) showSpatialRows();
}

spatialOpen.onclick = () => {
  const current = model;
  const source = current?.source;
  if (!current || !source) return;
  if (current.spatial) {
    setSpatialVisibility(spatialNavigation.hidden);
    return;
  }
  void operate("spatialPreparing", async control => {
    const index = source.edition === "IFC4X3_ADD2"
      ? await inspectSpatialIndex(source.history ? await source.history.readSnapshot(editControl(control)) : source.snapshot, control)
      : await source.session.readSpatial(control);
    control.signal.throwIfAborted();
    current.spatial = index;
    setSpatialVisibility(true);
  });
};
spatialRows.onclick = event => {
  const button = event.target;
  if (!(button instanceof HTMLButtonElement)) return;
  const { spatialOpen: open, spatialSelect: select } = button.dataset;
  if (open !== undefined) visitSpatial(open);
  else if (select !== undefined) {
    const index = model?.spatial, parent = spatialParent, page = spatialPage;
    requestNavigationSelection(select, button, () => !!index && model?.spatial === index &&
      !spatialNavigation.hidden && spatialParent === parent && spatialPage === page && spatialRows.contains(button));
  }
};
spatialUp.onclick = () => visitSpatial(model?.spatial?.parentById.get(spatialParent) ?? "");
spatialPrevious.onclick = () => {
  spatialPage--;
  showSpatialRows();
  if (spatialPrevious.disabled) spatialTitle.focus();
};
spatialNext.onclick = () => {
  spatialPage++;
  showSpatialRows();
  if (spatialNext.disabled) spatialTitle.focus();
};

function requestNavigationSelection(target: string, origin: HTMLButtonElement, fresh: () => boolean): void {
  if (diagnosticDialog.open || target === committedEntity || origin.disabled) return;
  ++pickGeneration;
  requestOrdinarySelection(target, origin, fresh);
}
function showSlabNavigation(): void {
  const current = model, selected = entity.value;
  const owner = current?.source.edition === "IFC4X3_ADD2" && !current.typePreview && current.entities.get(selected)?.typeName === "IFCSLAB" ? selected : "";
  if (owner !== slabNavigationOwner) { slabNavigationOwner = owner; slabNavigationOffset = 0; }
  const ids = owner ? current?.slabOpenings?.get(owner) ?? [] : [];
  slabNavigationOffset = Math.min(slabNavigationOffset, Math.max(0, Math.ceil(ids.length / slabNavigationSize) - 1) * slabNavigationSize);
  slabNavigation.hidden = !owner || ids.length === 0 || !locale;
  if (slabNavigation.hidden || !locale) { slabNavigationCache = undefined; return; }
  const disabled = entity.disabled;
  const cached = slabNavigationCache;
  if (cached && cached.index === current?.slabOpenings && cached.owner === owner && cached.locale === locale && cached.offset === slabNavigationOffset && cached.disabled === disabled) return;
  slabNavigationCache = { index: current?.slabOpenings, owner, locale, offset: slabNavigationOffset, disabled };
  const text = labels[locale];
  slabNavigationTitle.textContent = text.slabOpeningsTitle;
  slabNavigationPrevious.textContent = text.slabPrevious; slabNavigationNext.textContent = text.slabNext;
  const page = ids.slice(slabNavigationOffset, slabNavigationOffset + slabNavigationSize);
  const fragment = document.createDocumentFragment();
  for (const id of page) {
    const item = document.createElement("li"), button = document.createElement("button");
    button.type = "button"; button.dataset.slabOpeningSelect = id; button.textContent = text.slabOpeningGo + " #" + id; button.disabled = disabled;
    item.append(button); fragment.append(item);
  }
  slabNavigationRows.replaceChildren(fragment);
  slabNavigationPage.textContent = (slabNavigationOffset + 1) + "–" + (slabNavigationOffset + page.length) + " / " + ids.length;
  slabNavigationPrevious.disabled = disabled || slabNavigationOffset === 0;
  slabNavigationNext.disabled = disabled || slabNavigationOffset + slabNavigationSize >= ids.length;
}
slabNavigationRows.onclick = event => {
  const button = event.target;
  if (!(button instanceof HTMLButtonElement) || !button.dataset.slabOpeningSelect) return;
  const index = model?.slabOpenings, owner = slabNavigationOwner, offset = slabNavigationOffset;
  requestNavigationSelection(button.dataset.slabOpeningSelect, button, () => !!index && model?.slabOpenings === index &&
    !slabNavigation.hidden && slabNavigationOwner === owner && slabNavigationOffset === offset && slabNavigationRows.contains(button));
};
slabNavigationPrevious.onclick = () => { slabNavigationOffset = Math.max(0, slabNavigationOffset - slabNavigationSize); showSlabNavigation(); (slabNavigationPrevious.disabled ? slabNavigationTitle : slabNavigationPrevious).focus(); };
slabNavigationNext.onclick = () => { slabNavigationOffset += slabNavigationSize; showSlabNavigation(); (slabNavigationNext.disabled ? slabNavigationTitle : slabNavigationNext).focus(); };

function showEntityPage(selected = committedEntity || entity.value): void {
  if (!locale || !model) return;
  const start = entityPage * entityPageSize;
  const page = matched.slice(start, start + entityPageSize);
  const choices = document.createDocumentFragment();
  const option = (id: string) => new Option("#" + id + " " + model!.entities.get(id)!.typeName, id);
  if (selected && model.entities.has(selected) && !page.includes(selected)) {
    const pinned = document.createElement("optgroup");
    pinned.label = labels[locale].searchSelected;
    pinned.append(option(selected));
    choices.append(pinned);
  }
  for (const id of page) choices.append(option(id));
  entity.replaceChildren(choices);
  if (selected && model.entities.has(selected)) entity.value = selected;
  searchResult.textContent = matched.length
    ? (start + 1 === start + page.length ? String(start + 1) : (start + 1) + "–" + (start + page.length)) + " / " + matched.length
    : labels[locale].searchEmpty;
  updateControls();
}

async function findEntities(): Promise<void> {
  const generation = ++searchGeneration;
  const current = model;
  const language = locale;
  if (!current || !language) return;
  const rawQuery = search.value.trim();
  const query = rawQuery.normalize("NFC").toLocaleLowerCase(language);
  const globalId = /^[0-3][0-9A-Za-z_$]{21}$/u.test(rawQuery);
  searchPending = false;
  if (!query) {
    matched = current.entityOrder;
  } else if (globalId) {
    const found = current.entitiesByGlobalId.get(rawQuery);
    matched = typeof found === "string" ? [found] : found ?? [];
  } else if (/^#?[0-9]+$/u.test(query)) {
    const id = query.replace(/^#?0*(?=[0-9])/u, "");
    matched = current.entities.has(id) ? [id] : [];
  } else {
    const prior = lastTextSearch;
    const previousMatches = prior?.model === current && prior.language === language && query.startsWith(prior.query) ? prior.ids : undefined;
    if (previousMatches && prior?.query === query) {
      matched = previousMatches;
      entityPage = 0;
      showEntityPage();
      return;
    }
    searchPending = true;
    updateControls();
    const results: string[] = [];
    const candidates = previousMatches ?? current.entityOrder;
    const typeMatches = new Map<string, boolean>();
    let completed = 0;
    for (const id of candidates) {
      const declaration = current.entities.get(id)!;
      const type = declaration.typeName;
      let matches = typeMatches.get(type);
      if (matches === undefined) {
        matches = type.toLocaleLowerCase(language).includes(query);
        if (typeMatches.size < 2048) typeMatches.set(type, matches);
      }
      const currentName = declaration.fields.get("name")?.value;
      if (matches || currentName?.normalize("NFC").toLocaleLowerCase(language).includes(query)) results.push(id);
      if (++completed % 1024 !== 0) continue;
      searchResult.textContent = labels[language].searching + " · " + completed + " / " + candidates.length;
      await hostContinuations.yieldContinuation();
      if (generation !== searchGeneration || current !== model) return;
    }
    matched = results;
    lastTextSearch = { model: current, language, query, ids: results };
  }
  searchPending = false;
  entityPage = 0;
  showEntityPage();
}

search.oninput = () => void findEntities();
searchPrevious.onclick = () => {
  entityPage--;
  showEntityPage();
  if (searchPrevious.disabled) entity.focus();
};
searchNext.onclick = () => {
  entityPage++;
  showEntityPage();
  if (searchNext.disabled) entity.focus();
};

language.onchange = () => {
  if(replaceModel.open){language.value=locale??"";return;}
  const selected = language.value;
  if (selected !== "en" && selected !== "de") return;
  const previousLocale = locale;
  locale = selected;
  resetCapPanel();
  document.documentElement.lang = selected;
  recoveryPanel.setLocale(selected);
  element("editor").hidden = false;
  const text = labels[selected];
  sample.textContent = text.sample;
  newDocument.textContent = text.newDocument;
  element("new-edition-label").textContent = text.newEdition;
  element("new-edition-choice").textContent = text.newChoose;
  save.textContent = text.export;
  saveZip.textContent = text.exportZip;
  downloadPreview.textContent = text.downloadPreview;
  apply.textContent = text.apply;
  unset.textContent = text.unset;
  cancel.textContent = text.cancel;
  undo.textContent = text.undo;
  redo.textContent = text.redo;
  element("frame-label").textContent = text.frame;
  frameStop.textContent = text.frameStop;
  element("metadata-title").textContent = text.metadata;
  element("document-label").textContent = text.documentName;
  documentApply.textContent = text.documentApply;
  inspectGeometry.textContent = text.inspectGeometry;
  element("beam-section-width-label").textContent = text.beamProfileWidth;
  element("beam-section-height-label").textContent = text.beamProfileHeight;
  element("beam-section-origin").textContent = text.beamSectionOrigin;
  extrusionApply.textContent = text.extrusionApply;
  element("placement-label").textContent = text.placementLabel;
  placementApply.textContent = text.placementApply;
  element("rotation-label").textContent = text.rotationDegrees;
  rotationApply.textContent = text.rotationApply;
  element("opening-x-label").textContent = text.openingX;
  element("opening-y-label").textContent = text.openingY;
  element("opening-z-label").textContent = text.openingZ;
  element("opening-length-label").textContent = text.openingLength;
  element("opening-thickness-label").textContent = text.openingThickness;
  element("opening-height-label").textContent = text.openingHeight;
  element("opening-filling-kind-label").textContent = text.fillKind;
  element("opening-filling-kind-door").textContent = text.fillDoor;
  element("opening-filling-kind-window").textContent = text.fillWindow;
  labelOpeningFilling();
  element("duplicate-wall-title").textContent = model?.entities.get(entity.value)?.typeName === "IFCSLAB" ? text.duplicateSlab : model?.entities.get(entity.value)?.typeName === "IFCCOLUMN" ? text.duplicateColumn : model?.entities.get(entity.value)?.typeName === "IFCBEAM" ? text.duplicateBeam : text.duplicateWall;
  element("duplicate-wall-x-label").textContent = text.duplicateX;
  element("duplicate-wall-y-label").textContent = text.duplicateY;
  duplicateApply.textContent = model?.entities.get(entity.value)?.typeName === "IFCSLAB" ? text.duplicateSlab : model?.entities.get(entity.value)?.typeName === "IFCCOLUMN" ? text.duplicateColumn : model?.entities.get(entity.value)?.typeName === "IFCBEAM" ? text.duplicateBeam : text.duplicateWall;
  element("delete-occurrence-title").textContent = text.deleteOccurrence;
  element("delete-occurrence-description").textContent = text.confirmDeletion;
  deleteApply.textContent = text.deleteOccurrence;
  spatialOpen.textContent = text.spatialOpen;
  spatialUp.textContent = text.spatialUp;
  spatialPrevious.textContent = text.spatialPrevious;
  spatialNext.textContent = text.spatialNext;
  refineOpenings.textContent = text.refineOpenings;
  showHidden.textContent = text.showHidden;
  showSpatialRows();
  element("wall-title").textContent = text.prismTitle;
  element("prism-storey-label").textContent = text.prismStorey;
  if (prismStorey.options[0]?.value === "") prismStorey.options[0].text = text.prismChooseStorey;
  element("prism-kind-label").textContent = text.prismKind;
  element("prism-wall").textContent = text.prismWall;
  element("prism-slab").textContent = text.prismSlab;
  element("prism-column").textContent = text.prismColumn;
  element("prism-round-column").textContent = text.prismRoundColumn;
  element("prism-beam").textContent = text.prismBeam;
  element("wall-name-label").textContent = text.prismName;
  element("wall-x-label").textContent = text.wallX;
  element("wall-y-label").textContent = text.wallY;
  showPrism();
  draftSave.textContent = text.draftSave;
  draftResume.textContent = text.draftResume;
  draftCopy.textContent = text.draftCopy;
  element("draft-chooser-title").textContent = text.draftChooser;
  element("draft-documents-label").textContent = text.draftDocuments;
  element("draft-revisions-label").textContent = text.draftRevisions;
  draftDocumentsNext.textContent = text.draftNextDocuments;
  draftRevisionsNext.textContent = text.draftNextRevisions;
  draftOpen.textContent = text.draftOpen;
  draftClose.textContent = text.draftClose;
  draftDocumentsPrevious.textContent = text.draftPreviousDocuments;
  draftRevisionsPrevious.textContent = text.draftPreviousRevisions;
  replaceTitle.textContent = text.draftReplaceAccept;
  replaceMessage.textContent = text.draftReplace;
  replaceKeep.textContent = text.draftReplaceCancel;
  replaceConfirm.textContent = text.draftReplaceAccept;
  findingPrevious.textContent = text.findingPrevious;
  findingNext.textContent = text.findingNext;
  pan.textContent = text.pan;
  fit.textContent = text.fit;
  focusSelection.textContent = text.focusSelection;
  element("section-title").textContent = text.section;
  element("section-label").textContent = text.sectionEnabled;
  element("section-axis-label").textContent = text.sectionAxis;
  element("section-side-label").textContent = text.sectionSide;
  element("section-positive").textContent = text.sectionPositive;
  element("section-negative").textContent = text.sectionNegative;
  element("section-offset-label").textContent = text.sectionOffset;
  updateSectionStatus();
  element("direction-label").textContent = text.direction;
  directrixToggle.textContent = text.directrixToggle;
  element("swept-directrix-info").textContent = text.directrixInfo;
  axisToggle.textContent = text.referenceAxes;
  element("reference-axes-info").textContent = text.referenceAxesInfo;
  wireframeToggle.textContent = text.wireframe;
  element("inspector-width-label").textContent = text.inspectorWidth;
  surfaceEdgesToggle.textContent = text.surfaceEdges;
  for (const view of ["orbit", "top", "bottom", "front", "back", "side"] as const) element("direction-" + view).textContent = text[view];
  element("direction-left").textContent = text.leftSide;
  measure.textContent = text.measure;
  measureCenter.textContent = text.measureCenter;
  element("measure-target-label").textContent = text.measureTarget;
  element("measure-target-surface").textContent = text.measureSurface;
  element("measure-target-grid").textContent = text.measureReferenceGrid;
  measureSnap.textContent = text.measureSnap;
  measureVertexPrevious.textContent=text.measureVertexPrevious;measureVertexNext.textContent=text.measureVertexNext;measureVertexUse.textContent=text.measureVertexUse;
  measureClear.textContent = text.measureClear;
  element("measure-keyboard").textContent = text.measureKeyboard;
  dropOverlay.textContent = text.dropFile;
  inspectProperties.textContent = text.inspectProperties;
  element("property-label").textContent = text.property;
  element("property-value-label").textContent = text.propertyValue;
  element("property-number-label").textContent = text.propertyValue;
  element("property-boolean-label").textContent = text.propertyValue;
  element("property-true").textContent = text.propertyTrue;
  element("property-false").textContent = text.propertyFalse;
  propertyUnknown.textContent = text.propertyUnknown;
  propertyApply.textContent = text.propertyApply;
  propertyPrevious.textContent = text.propertyPrevious;
  propertyNext.textContent = text.propertyNext;
  element("create-property-title").textContent = text.propertyCreate;
  element("create-property-set-label").textContent = text.propertySet;
  element("create-property-name-label").textContent = text.propertyName;
  element("create-property-type-label").textContent = text.propertyType;
  element("create-property-type-empty").textContent = text.propertyTypeChoice;
  element("create-property-type-text").textContent = text.propertyTypeText;
  element("create-property-type-identifier").textContent = text.propertyTypeIdentifier;
  element("create-property-type-multiline").textContent = text.propertyTypeMultiline;
  element("create-property-type-integer").textContent = text.propertyTypeInteger;
  element("create-property-type-real").textContent = text.propertyTypeReal;
  element("create-property-type-boolean").textContent = text.propertyTypeBoolean;
  element("create-property-type-logical").textContent = text.propertyTypeLogical;
  element("create-property-value-label").textContent = text.propertyValue;
  element("create-property-text-label").textContent = text.propertyValue;
  element("create-property-boolean-label").textContent = text.propertyValue;
  element("create-property-boolean-true").textContent = text.propertyTrue;
  element("create-property-boolean-false").textContent = text.propertyFalse;
  propertyCreateUnknown.textContent = text.propertyUnknown;
  propertyCreateApply.textContent = text.propertyCreate;
  showDraft(draftMessage);
  searchPrevious.textContent = text.searchPrevious;
  searchNext.textContent = text.searchNext;
  element("search-label").textContent = text.search;
  for (const id of ["file", "entity", "field"] as const) element(id + "label").textContent = text[id];
  element("editlabel").textContent = text.edit;
  element("note").textContent = text.note;
  for (const id of ["left", "right", "up", "down", "plus", "minus"] as const) element(id).setAttribute("aria-label", text[id]);
  canvas.setAttribute("aria-label", text.view);
  if (operation) setStatus(operation.phase, operation.progress);
  else modelStatus();
  for (const option of field.options) option.textContent = text[option.value as TextField] ?? text.name;
  const key = field.value as TextField, slot = model?.entities.get(entity.value)?.fields.get(key);
  element("namelabel").textContent = text[key] ?? text.name;
  name.placeholder = slot && slot.value === undefined ? text.emptyField : "";
  const idText = globalIdText();
  element("global-id-label").textContent = idText.label;
  globalIdCopy.textContent = idText.copy;
  globalIdValue.placeholder = idText.absent;
  globalIdStatus.textContent = "";
  if (model?.source.edition === "IFC4X3_ADD2") {
    for (const option of propertySelector.options) {
      if (!/^\d+$/u.test(option.value)) continue;
      const row = model.propertyById.get(BigInt(option.value));
      if (row?.typeOwner !== undefined) option.textContent = propertyLabel(row);
    }
  }
  updateControls();
  refreshUnloadProtection();
  if (model) {
    const query = search.value.trim().normalize("NFC");
    if (!searchPending && previousLocale && query.toLocaleLowerCase(previousLocale) === query.toLocaleLowerCase(selected)) {
      const pinned = entity.querySelector("optgroup");
      if (pinned) pinned.label = text.searchSelected;
      if (!matched.length) searchResult.textContent = text.searchEmpty;
    } else void findEntities();
  }
  scheduleDraw();
};

function frameInput():FrameInput|undefined {const owner=model;if(!owner)return;const view=owner.typePreview?.view??placedPreview(owner);if(!view)return;const box=canvas.getBoundingClientRect(),pixelRatio=Math.min(2,devicePixelRatio);return{directrix:directrixVisible(owner,view,directrixCache)?directrixCache:undefined,axis:activeAxis(owner),owner,view,typeId:owner.typePreview?.id,camera:{...camera},width:Math.max(1,Math.round(box.width*pixelRatio)),height:Math.max(1,Math.round(box.height*pixelRatio)),pixelRatio,section:activeSection(owner),wireframe,retainSourceVertices:measuring&&snapEnabled&&!surfaceEdges&&!wireframe};}
function sameFrameInput(a:FrameInput|undefined,b:FrameInput|undefined):boolean {return !!a&&!!b&&a.directrix===b.directrix&&a.axis===b.axis&&a.owner===b.owner&&a.view===b.view&&a.typeId===b.typeId&&a.width===b.width&&a.height===b.height&&a.pixelRatio===b.pixelRatio&&a.camera.yaw===b.camera.yaw&&a.camera.pitch===b.camera.pitch&&a.camera.zoom===b.camera.zoom&&a.camera.panX===b.camera.panX&&a.camera.panY===b.camera.panY&&a.wireframe===b.wireframe&&a.retainSourceVertices===b.retainSourceVertices&&a.section?.axis===b.section?.axis&&a.section?.side===b.section?.side&&Object.is(a.section?.offset,b.section?.offset);}
function scheduleDraw(): void {
  if((keyboardSelection&&!sameFrameInput(keyboardSelection.frame.input,frameInput()))||(keyboardPending&&!sameFrameInput(keyboardPending.frame.input,frameInput()))){pickGeneration++;keyboardPending=undefined;keyboardIssue=undefined;clearKeyboardVertex();}
  downloadPreview.disabled = true;
  const direction=viewportDirection(camera);
  if(viewDirection.value!==direction)viewDirection.value=direction;
  if(pendingFrame){
    const next=frameInput(),same=sameFrameInput(pendingFrame.input,next);
    if(same||pendingFrame.protected&&next?.owner===pendingFrame.input.owner&&next.view===pendingFrame.input.view){pendingFrame.queued=true;return;}
    const sameView=next?.owner===pendingFrame.input.owner&&next.view===pendingFrame.input.view;
    cancelAnimationFrame(frame);pendingFrame.cancel();pendingFrame=undefined;frame=0;protectNextFrame=!!sameView;showFrameProgress();
  }
  if(!frame)frame=requestAnimationFrame(draw);
}

function sectionFocusOffset(value: number, min: number, max: number): number {
 if (![value, min, max].every(Number.isFinite) || !(min < max) || value === min || value === max) return value;
 const roundedMin = Number(min.toPrecision(15)), roundedMax = Number(max.toPrecision(15));
 if (roundedMin === roundedMax) return value;
 if (value === roundedMin) return min;
 if (value === roundedMax) return max;
 return value;
}

function updateSectionStatus(): void {
  const value = sectionFocusOffset(Number(sectionOffset.value), Number(sectionOffset.min), Number(sectionOffset.max));
  sectionStatus.textContent = locale && sectionEnabled.checked && Number.isFinite(value) ? new Intl.NumberFormat(locale, { maximumSignificantDigits: 8, useGrouping: false }).format(value) + " m" : "";
}
function setSectionRange(): void {
  const bounds = (model?.typePreview?.view ?? placedPreview(model))?.bounds;
  if (!bounds) return;
  const axis = sectionAxis.value === "y" ? 1 : sectionAxis.value === "z" ? 2 : 0;
  const low = bounds.min[axis], high = bounds.max[axis];
  sectionOffset.min = String(low); sectionOffset.max = String(high); sectionOffset.value = String(low / 2 + high / 2);
  updateSectionStatus();
}
function resetSection(): void {
  sectionEnabled.checked = false; sectionAxis.value = "x"; sectionSide.value = "positive";
  setSectionRange();
}
function invalidatePreviewFrame(): void {
  keyboardPending=undefined;keyboardIssue=undefined;clearKeyboardVertex();
  pickGeneration++; rendered = undefined;
  if (frame) cancelAnimationFrame(frame);
  frame = 0;
  pendingFrame?.cancel(); pendingFrame = undefined; protectNextFrame=false;
}
function scheduleSectionDraw(): void {
  pickGeneration++; rendered=undefined;
  resetMeasurement(); updateControls(); updateSectionStatus(); scheduleDraw();
}
axisToggle.onclick = () => {
 if(axisToggle.disabled)return;
 if(axisOn){axisOn=false;if(measuring&&!surfaceMeasurementAvailable())resetMeasurement(true);modelStatus();updateControls();scheduleDraw();return;}
 const owner=model;if(!owner||owner.source.edition!=="IFC4X3_ADD2")return;
 const source=owner.source,edit=editIdentity,revision=owner.source.history?.revision??0;
 if(axisCache?.owner===owner&&axisCache.source===source&&axisCache.edit===edit&&axisCache.revision===revision){
  axisOn=true;modelStatus();updateControls();scheduleDraw();return;
 }
 const focus=document.activeElement===axisToggle?new AbortController():undefined;
 let moved=false;
 const noteInteraction=(event:Event)=>{if(event.isTrusted&&event.target!==axisToggle)moved=true;};
 if(focus)for(const type of ["pointerdown","keydown","focusin"])document.addEventListener(type,noteInteraction,{capture:true,signal:focus.signal});
 void operate("previewing",async control=>{
  try{
   const snapshot=source.history?await source.history.readSnapshot(editControl(control)):source.snapshot;
   const result=await inspectAxisLines(snapshot,control);control.signal.throwIfAborted();
   if(model!==owner||owner.source!==source||editIdentity!==edit||(source.history?.revision??0)!==revision||owner.typePreview||activeSection(owner)||!referenceAxesAvailable(owner))throw Error("axis.stale");
   if(result.unsupported.length)throw Error("axis.unsupported");
   if(result.lines.length>256)throw Error("axis.limit");
   if(!result.lines.length)throw Error("axis.empty");
   const lines=owner.placed.meshes.length?result.lines:result.lines.filter(line=>line.kind==="grid");
   const framing=owner.placed.meshes.length?undefined:axisFraming(lines);
   if(!owner.placed.meshes.length&&!framing)throw Error("axis.empty");
   axisCache={owner,source,edit,revision,lines,framing,gridBounds:gridSelectionBounds(lines)};
   axisOn=true;
   if(framing){const fitted=fitVisiblePreview();if(fitted)Object.assign(camera,fitted);}
   updateControls();scheduleDraw();
  }catch(error){if(control.signal.aborted)throw error;if(error instanceof Error&&["axis.stale","axis.unsupported","axis.limit","axis.empty"].includes(error.message))throw error;throw Error("axis.failed");}
 }).finally(()=>{
  if(!focus)return;
  focus.abort();
  if(!moved&&model===owner&&owner.source===source&&editIdentity===edit&&(source.history?.revision??0)===revision&&!operation&&!axisToggle.disabled&&document.activeElement===document.body)axisToggle.focus({preventScroll:true});
 });
};
lowerWireStop.onclick=()=>{lowerWireController?.abort();};
lowerWireButton.onclick=()=>{
 const owner=model,selected=committedEntity;if(!owner||owner.source.edition!=='IFC4X3_ADD2'||owner.source.history||!/^\d+$/u.test(selected)||owner.original.size>250000)return;
 const source=owner.source,edit=editIdentity,view=placedPreview(owner),generation=pickGeneration;if(!view)return;
 if(directrixCache?.kind==='advanced-wire'&&directrixVisible(owner,view,directrixCache)){directrixOn=false;lowerWireMessage='idle';updateControls();scheduleDraw();return;}
 const fresh=()=>model===owner&&owner.source===source&&editIdentity===edit&&committedEntity===selected&&entity.value===selected&&placedPreview(owner)===view&&pickGeneration===generation&&!owner.typePreview&&!activeSection(owner)&&!owner.visibility&&!owner.isolation;
 const controller=new AbortController();lowerWireController=controller;lowerWireMessage='working';updateControls();
 void (async()=>{try{const text=await owner.original.text();const result=await inspectRoleWire(text,BigInt(selected),view.findings,{signal:controller.signal,checkCurrent:()=>{if(!fresh())throw Error('wire.stale');}});if(!fresh())return;lowerWireEvidence=result;directrixCache={kind:'advanced-wire',owner,source,edit,revision:0,selected,view,lines:result.lines,bounds:result.bounds};directrixOn=true;lowerWireMessage='done';const fitted=fitVisiblePreview();if(fitted)Object.assign(camera,fitted);scheduleDraw();}catch{if(fresh())lowerWireMessage=controller.signal.aborted?'cancelled':'failed';}finally{const restoreFocus=lowerWireController===controller&&document.activeElement===lowerWireStop&&fresh();if(lowerWireController===controller)lowerWireController=undefined;updateControls();if(restoreFocus&&!lowerWireButton.hidden&&!lowerWireButton.disabled&&document.activeElement===document.body)lowerWireButton.focus();}})();
};
directrixToggle.onclick = () => {
 if(directrixToggle.disabled || operation)return;
 if(directrixOn){directrixOn=false;updateControls();scheduleDraw();return;}
 const owner=model,selected=committedEntity;if(!owner||owner.source.edition!=="IFC4X3_ADD2"||!selected)return;
 const source=owner.source,edit=editIdentity,view=placedPreview(owner),revision=source.history?.revision??0,visibility=owner.visibility,isolation=owner.isolation,generation=pickGeneration;
 if(!view)return;
 const fresh=()=>model===owner&&owner.source===source&&editIdentity===edit&&committedEntity===selected&&entity.value===selected&&placedPreview(owner)===view&&owner.visibility===visibility&&owner.isolation===isolation&&pickGeneration===generation&&!owner.typePreview&&!activeSection(owner)&&(source.history?.revision??0)===revision;
 if(directrixCache&&fresh()&&directrixCache.owner===owner&&directrixCache.source===source&&directrixCache.edit===edit&&directrixCache.selected===selected&&directrixCache.view===view){directrixOn=true;updateControls();scheduleDraw();return;}
 void operate("directrixPreview",async control=>{
  const check=()=>{control.signal.throwIfAborted();if(!fresh())throw Error("directrix.stale");};
  try{check();const snapshot=source.history?await source.history.readSnapshot(editControl(control)):source.snapshot;check();const result=await inspectSelectedDirectrix(snapshot,BigInt(selected),control,check);check();directrixCache={owner,source,edit,revision,selected,view,lines:result.lines,bounds:result.bounds};directrixOn=true;updateControls();scheduleDraw();}
  catch(error){if(control.signal.aborted)throw error;if(error instanceof Error&&error.message==="directrix.stale")throw error;throw Error("directrix.unavailable");}
 });
};
surfaceEdgesToggle.onclick = () => {
  if (surfaceEdgesToggle.disabled) return;
  surfaceEdges = !surfaceEdges;
  updateControls();
  scheduleDraw();
};
wireframeToggle.onclick = () => {
  wireframe = !wireframe;
  pickGeneration++; rendered=undefined;
  updateControls();
  scheduleDraw();
};
sectionEnabled.onchange = scheduleSectionDraw;
sectionAxis.onchange = () => { setSectionRange(); scheduleSectionDraw(); };
sectionSide.onchange = scheduleSectionDraw;
sectionOffset.oninput = scheduleSectionDraw;

function showFrameProgress(value?: number): void {
  const returnFocus = value === undefined && document.activeElement === frameStop;
  frameControls.hidden = value === undefined;
  if (returnFocus && (document.activeElement === frameStop || document.activeElement === document.body)) canvas.focus({preventScroll:true});
  if (value !== undefined) frameProgress.value = Math.max(0, Math.min(1, value));
}

function draw(): void {
  frame = 0;
  const protectedFrame=protectNextFrame;protectNextFrame=false;
  const input=frameInput();
  if(!input)return;
  const current=input.owner,typePreview=current.typePreview,view=input.view,pixelRatio=input.pixelRatio,width=input.width,height=input.height;
  const context = canvas.getContext("2d");
  if (!context) return;
  const section = input.section;
  const drawn = rendered;
  const reusable = drawn && sameFrameInput(drawn.input,input) ? drawn : undefined;
  const pickIndex = reusable ? reusable.pickIndex : view.work > 16000 ? new PreviewPickIndex(width, height, pixelRatio) : undefined;
  const settings = { view, camera: input.camera, width, height, pixelRatio, selected: entity.value, pickIndex, section, wireframe:input.wireframe, surfaceEdges, retainSourceVertices:input.retainSourceVertices,
    identify: (mesh: IfcTriangleMesh) => {
      const id = typePreview?.id ?? String(mesh.productId ?? mesh.entityId);
      return current.entities.has(id) ? id : undefined;
    },
  };
  const failed = () => {
    rendered = undefined; pendingFrame = undefined; frame = 0; protectNextFrame = false;
    pickGeneration++;
    frameFailure = {owner: current, view};
    showFrameProgress();
    updateFrameFailure();
    updatePreviewDownload();
    if (section) sectionStatus.textContent = locale ? labels[locale].sectionError : "";
  };
  let projection: ReturnType<typeof previewProjection>;
  try { projection = reusable?.projection ?? previewProjection(!view.meshes.length&&(lowerWireFraming(current,view)||input.axis?.framing)?{...settings,view:lowerWireFraming(current,view)??input.axis!.framing!}:settings); }
  catch { failed(); return; }
  let intermediate: ((faces: PreviewFace[]) => Generator<number, void>) | undefined;
  const render = (target: CanvasRenderingContext2D, interruptible: boolean) => reusable
    ? paintPreviewFaces(target, reusable.faces, settings)
    : drawPreview(target, settings, interruptible, projection.project, intermediate);
  const publish = (faces: PreviewFace[]) => {
    const gridTargets:ReferenceGridMeasureTarget[]=[];
    let visibleAxisLines = 0;
    if(input.axis){
      context.save();
      try{
        context.strokeStyle="#df2e97";
        context.setLineDash([6*pixelRatio,4*pixelRatio]);
        const labels:NonNullable<ReturnType<typeof placeReferenceGridLabel>>[]=[];
        context.font=(12*pixelRatio)+"px system-ui, sans-serif";
        context.textAlign="center";
        context.textBaseline="middle";
        for(const line of input.axis.lines){
          const id=String(line.productId);
          if(!axisProductVisible(current,id))continue;
          const start=projection.project(line.points[0]),end=projection.project(line.points[1]);
          if(!start.every(Number.isFinite)||!end.every(Number.isFinite))continue;
          visibleAxisLines++;
          const grid=line.kind==="grid";
          if(grid&&current.entities.has(id))gridTargets.push({id,start,end,world:line.points});
          if(line.axisTag){
            const placed=placeReferenceGridLabel(line.axisTag,start,end,context.measureText(line.axisTag).width,width,height,pixelRatio,labels);
            if(placed)labels.push(placed);
          }
          context.lineWidth=(grid&&id===committedEntity?3:2)*pixelRatio;
          context.beginPath();context.moveTo(start[0],start[1]);context.lineTo(end[0],end[1]);context.stroke();
        }
        context.setLineDash([]);
        context.lineJoin="round";
        context.lineWidth=3*pixelRatio;
        context.strokeStyle="#fff";
        context.fillStyle="#2b1539";
        for(const label of labels){context.strokeText(label.text,label.x,label.y);context.fillText(label.text,label.x,label.y);}
      }finally{context.restore();}
    }
    if(input.directrix&&directrixVisible(current,view,input.directrix)){context.save();try{context.strokeStyle="#00d8e8";context.lineWidth=2*pixelRatio;context.setLineDash([]);context.beginPath();for(const line of input.directrix.lines){const a=projection.project(line[0]),b=projection.project(line[1]);if(![...a,...b].every(Number.isFinite))continue;context.moveTo(a[0],a[1]);context.lineTo(b[0],b[1]);}context.stroke();}finally{context.restore();}}
    if (measuring && view === (model?.typePreview?.view ?? placedPreview(model))) drawMeasurement(context, settings, projection.project, measured);
    const hadKeyboard=!!keyboardSelection||!!keyboardPending;if(keyboardPending){keyboardPending=undefined;pickGeneration++;}if(keyboardSelection){keyboardAnchor={input:keyboardSelection.frame.input,point:keyboardSelection.vertices[keyboardSelection.index]!.point};clearKeyboardVertex(true);}
    rendered = { input, view, faces, width, height, pixelRatio, camera: settings.camera, section, wireframe: settings.wireframe, projection, gridTargets, visibleAxisLines, pickIndex };if(hadKeyboard||measuring&&snapEnabled)updateMeasurement();
    frameFailure = undefined; updateFrameFailure();
  };
  const repeating=Array.from(view.textures?.values()??[]).some(texture=>texture.repeatBoth||texture.mixed);
  if (!pickIndex&&!repeating) {
    try {
      if(canvas.width!==width)canvas.width=width;if(canvas.height!==height)canvas.height=height;
      showFrameProgress();
      context.clearRect(0, 0, width, height);
      const steps = render(context, false);
      for (let result = steps.next(); ; result = steps.next()) {
        if (!result.done) continue;
        publish(result.value);
        updatePreviewDownload();
        return;
      }
    } catch { failed(); return; }
  }
  const buffer = document.createElement("canvas");
  buffer.width = width;
  buffer.height = height;
  const target = buffer.getContext("2d");
  if (!target) { failed(); return; }
  let interimReady=false,interimShown=false,prior:HTMLCanvasElement|undefined;
  if(!reusable&&view.work>16000&&width*height<=4000000&&canvas.width*canvas.height<=4000000&&surfaceEdges&&!input.wireframe&&!section&&!input.axis&&!input.directrix&&!measuring&&!view.textures?.size){
    intermediate=function*(faces){if(faces.length<=60000)return;const stride=Math.max(1,Math.ceil(faces.length/60000)),subset:PreviewFace[]=[];for(let i=0;i<faces.length;i+=stride){subset.push(faces[i]!);if(subset.length%256===0)yield 0.65;}for(const _ of paintPreviewFaces(target,subset,{...settings,surfaceEdges:false}))yield 0.65;interimReady=true;yield 0.66;};
  }
  const steps = render(target, true);
  let cancelContinuation: (() => void) | undefined;
  const job = { input, protected:protectedFrame, queued: false, cancel: () => {
    cancelContinuation?.();
    steps.return([]);
    if(interimShown&&prior){if(canvas.width!==prior.width)canvas.width=prior.width;if(canvas.height!==prior.height)canvas.height=prior.height;context.clearRect(0,0,prior.width,prior.height);context.drawImage(prior,0,0);prior.width=prior.height=0;prior=undefined;interimShown=false;}
  } };
  pendingFrame = job;
  showFrameProgress(0);
  const schedulePreparation = () => {
    if (document.hidden) frame = requestAnimationFrame(advance);
    else cancelContinuation = hostContinuations.schedule(advance, 0);
  };
  const advance = () => {
    if (pendingFrame !== job) return;
    frame = 0;
    cancelContinuation = undefined;
    const until = performance.now() + 6;
    let result: IteratorResult<number, PreviewFace[]>;
    try {
      result = steps.next();
      while (!result.done && !interimReady && performance.now() < until) result = steps.next();
    } catch (error) { if(!sameFrameInput(input,frameInput())){pendingFrame=undefined;protectNextFrame=true;showFrameProgress(0);frame=requestAnimationFrame(draw);return;}failed(); return; }
    if(interimReady){interimReady=false;frame=requestAnimationFrame(()=>{frame=0;if(pendingFrame!==job)return;if(!sameFrameInput(input,frameInput())||job.queued){pendingFrame=undefined;protectNextFrame=true;showFrameProgress(0);frame=requestAnimationFrame(draw);return;}try{prior=document.createElement("canvas");prior.width=canvas.width;prior.height=canvas.height;const old=prior.getContext("2d");if(!old)throw Error("canvas");old.drawImage(canvas,0,0);if(canvas.width!==width)canvas.width=width;if(canvas.height!==height)canvas.height=height;context.clearRect(0,0,width,height);context.drawImage(buffer,0,0);interimShown=true;rendered=undefined;downloadPreview.disabled=true;target.clearRect(0,0,width,height);schedulePreparation();}catch{failed();}});return;}
    if (!result.done) {
      showFrameProgress(result.value);
      schedulePreparation();
      return;
    }
    const faces = result.value;
    if(!sameFrameInput(input,frameInput())){pendingFrame=undefined;protectNextFrame=true;showFrameProgress(0);frame=requestAnimationFrame(draw);return;}
    frame = requestAnimationFrame(() => {
      if (pendingFrame !== job) return;
      frame = 0;
      if(!sameFrameInput(input,frameInput())){pendingFrame=undefined;protectNextFrame=true;showFrameProgress(0);frame=requestAnimationFrame(draw);return;}
      try {
        if(canvas.width!==width)canvas.width=width;if(canvas.height!==height)canvas.height=height;
        context.clearRect(0, 0, width, height);
        context.drawImage(buffer, 0, 0);
        if(prior){prior.width=prior.height=0;prior=undefined;}interimShown=false;
        publish(faces);
        pendingFrame = undefined;
        if (job.queued) frame = requestAnimationFrame(draw);
        else { showFrameProgress(); updatePreviewDownload(); }
      } catch { failed(); }
    });
  };
  schedulePreparation();
}

frameStop.onclick = () => {
  cancelAnimationFrame(frame);
  frame = 0;
  pendingFrame?.cancel();
  pendingFrame = undefined; protectNextFrame=false;
  showFrameProgress();
  updatePreviewDownload();
};

async function operate(kind: OperationKind, task: (control: OperationControl) => Promise<void>): Promise<void> {
  if (!locale || (operation && (kind !== "opening" || operation.kind !== "opening"))) return;
  operation?.controller.abort();
  retryImportRead=undefined;retryImport.hidden=true;
  const controller = new AbortController();
  const { signal } = controller;
  const focusOrigin = document.activeElement;
  const active: ActiveOperation = { kind, controller, phase: kind, progress: "" };
  operation = active;
  updateControls();
  setStatus(kind);
  const progressIntervalMs = 50;
  let previousProgressLabel: Label | undefined;
  let nextProgressAt = 0;
  const progress: NonNullable<IfcIoControl["progress"]> = ({ phase, completed, total }) => {
    if (operation?.controller !== controller || signal.aborted) return;
    const label = kind === "opening" && phase === "snapshot-planning" ? "snapshotPlanning" :
      kind === "opening" && phase === "snapshot-transfer" ? "snapshotTransfer" :
      kind === "opening" && phase === "prototype-geometry" ? "buildingGeometry" :
      kind === "opening" && phase === "prototype-preview" ? "preview" : kind === "opening" && phase === "edition-detect" ? "editionDetect" : kind === "opening" && phase === "edition-header" ? "editionHeader" : kind;
    const now = performance.now();
    if (label === previousProgressLabel && now < nextProgressAt) return;
    previousProgressLabel = label;
    nextProgressAt = now + progressIntervalMs;
    active.phase = label;
    active.progress = total > 0 ? completed + " / " + total : "";
    setStatus(active.phase, active.progress);
  };
  try {
    await task({ signal, progress, batchSize: 1024 });
    if (operation?.controller === controller) modelStatus();
  } catch (failure) {
    if (operation?.controller === controller) {
      const propertyMessage = failure instanceof Error && locale ? propertyInputErrors.get(failure.message)?.[locale] : undefined;
      if (signal.aborted) setStatus("cancelled");
      else if (propertyMessage) setStatus("error", propertyMessage);
      else if (failure instanceof IfcUtf8Error) setStatus("encoding");
      else if (failure instanceof IfcWorkerLivenessError) setStatus("error",locale==="de"?"Der IFC-Import reagiert nicht. Versuchen Sie es erneut.":"The IFC import stopped responding. Try again.");
      else if (failure instanceof IfcWorkerUnavailableError) setStatus("error", locale === "de" ? "Der IFC-Worker ist nicht verfügbar." : "The IFC worker is unavailable.");
      else if (failure instanceof IfcEditionResponseError) setStatus("error", locale === "de" ? "Der IFC-Worker hat ungültig geantwortet. Bitte erneut versuchen." : "The IFC worker returned an invalid response. Try again.");
      else if (failure instanceof IfcEditionDetectError) setStatus(failure.reason === "work-limit" ? "editionLimit" : failure.reason === "unsupported" ? "editionUnsupported" : failure.reason === "encoding" ? "encoding" : "editionMalformed");
      else if (kind === "savingPreview") setStatus("previewPngError");
      else if (failure instanceof IfcZipError) setStatus(kind === "saving" ? "archiveWrite" : "archive", locale === "de" ? ifcZipGerman[failure.reason] : ifcZipEnglish[failure.reason]);
      else if (failure instanceof Error && ["ifc.scalar.input","ifc.scalar.range","ifc.scalar.type"].includes(failure.message)) setStatus("error", locale === "de" ? "Der Wert ist ungültig oder außerhalb des Bereichs." : "The value is invalid or outside the supported range.");
      else if (failure instanceof Error && (failure.message === "ifc.name.exchange-length" || failure.message === "ifc.name.invalid")) setStatus("error", locale === "de" ? "Der Name ist ungültig oder zu lang." : "Name is invalid or too long.");
      else if (failure instanceof Error && (failure.message === "ifc.long-name.exchange-length" || failure.message === "ifc.long-name.invalid")) setStatus("error", locale === "de" ? "Der Langname ist ungültig oder zu lang." : "Long name is invalid or too long.");
      else if (failure instanceof Error && (failure.message === "ifc.tag.exchange-length" || failure.message === "ifc.tag.invalid")) setStatus("error", locale === "de" ? "Das Kennzeichen ist ungültig oder zu lang." : "Tag is invalid or too long.");
      else if (failure instanceof Error && (failure.message === "ifc.object-type.exchange-length" || failure.message === "ifc.object-type.invalid")) setStatus("error", locale === "de" ? "Der Objekttyp ist ungültig oder zu lang." : "Object type is invalid or too long.");
      else if (failure instanceof Error && failure.message === "ifc.description.exchange-length") setStatus("error", locale === "de" ? "Die Beschreibung überschreitet nach STEP-Kodierung 32.767 Byte." : "Description exceeds 32,767 bytes after STEP encoding.");
      else if(failure instanceof Error&&failure.message==="disk.radius-unavailable")setStatus("error",locale==="de"?"Der Radius oder seine Vorschau hat sich geändert. Bitte erneut prüfen.":"The radius or its preview changed. Inspect it again.");
      else if(failure instanceof Error&&failure.message==="section.station-unavailable")setStatus("error",locale==="de"?"Die Stationen oder ihre Vorschau haben sich geändert. Bitte erneut prüfen.":"The stations or their preview changed. Inspect them again.");
      else if (failure instanceof Error && failure.message === "grid.axisStale") setStatus("gridStale");
      else if (failure instanceof Error && failure.message === "grid.axisTagInvalid") setStatus("gridInvalid");
      else if (failure instanceof Error && failure.message === "property.duplicate") setStatus("propertyDuplicate");
      else if (failure instanceof Error && failure.message === "property.quantity-range") setStatus("quantityRange");
      else if(failure instanceof Error&&failure.message==="ifc.material-replace.capacity")setStatus("error",locale==="de"?"Diese Sitzung hat die Grenze von 32 verschiedenen Materialzuordnungen erreicht. IFC exportieren und erneut öffnen, um fortzufahren.":"This session has reached its limit of 32 distinct material assignments. Export and reopen the IFC to continue.");
      else if(failure instanceof Error&&failure.message.startsWith("ifc.material-replace."))setStatus("error",locale==="de"?"Die Zuordnung hat sich geändert oder kann nicht sicher ersetzt werden. Bitte erneut prüfen.":"The assignment changed or cannot be safely replaced. Inspect it again.");
      else if (failure instanceof Error && failure.message === "material.assigned-or-ambiguous") setStatus("materialAssignmentUnavailable");
      else if (failure instanceof Error && failure.message === "material.selection") setStatus("materialSelectionUnavailable");
      else if (failure instanceof Error && failure.message === "property.reserved-set") setStatus("propertySetReserved");
      else if (failure instanceof Error && failure.message === "placement.rotation-unavailable") setStatus("rotationUnavailable");
      else if (failure instanceof Error && failure.message === "visibility.empty-selection") setStatus("emptyIsolation");
      else if (failure instanceof Error && failure.message === "wall.dimensions-unavailable") setStatus("wallDimensionsUnavailable");
      else if (failure instanceof Error && failure.message === "wall.section-unrepresentable") setStatus("wallSectionUnrepresentable");
      else if (failure instanceof Error && failure.message === "slab.dimensions-unavailable") setStatus("slabDimensionsUnavailable");
      else if (failure instanceof Error && failure.message === "slab-duplicate.unsupported") setStatus("slabDuplicateUnavailable");
      else if (failure instanceof Error && failure.message === "slab-duplicate.stale") setStatus("slabDuplicateStale");
      else if (failure instanceof Error && failure.message === "slab.section-unrepresentable") setStatus("slabSectionUnrepresentable");
      else if (failure instanceof Error && failure.message === "column-duplicate.unsupported") setStatus("columnDuplicateUnavailable");
      else if (failure instanceof Error && failure.message === "column-duplicate.stale") setStatus("columnDuplicateStale");
      else if (failure instanceof Error && failure.message === "beam-duplicate.unsupported") setStatus("beamDuplicateUnavailable");
      else if (failure instanceof Error && failure.message === "duplicate.placement") setStatus("duplicatePlacement");
      else if (failure instanceof Error && failure.message === "duplicate.association") setStatus("duplicateAssociation");
      else if (failure instanceof Error && failure.message === "duplicate.representation") setStatus("duplicateRepresentation");
      else if (failure instanceof Error && failure.message === "duplicate.containment") setStatus("duplicateContainment");
      else if (failure instanceof Error && failure.message === "door.stale") setStatus("openingStale");
      else if (failure instanceof Error && failure.message === "filling.stale") setStatus("fillingDepthStale");
      else if (failure instanceof Error && failure.message === "filling.thickness") setStatus("doorThickness");
      else if (failure instanceof Error && failure.message === "slab-cut.stale") setStatus("slabCutStale");
      else if (failure instanceof Error && failure.message === "beam.section-unrepresentable") setStatus("beamSectionUnrepresentable");
      else if (failure instanceof Error && failure.message === "column.section-unrepresentable") setStatus("columnSectionUnrepresentable");
      else if (failure instanceof Error && failure.message === "beam.stale") setStatus("beamStale");
      else if (failure instanceof Error && failure.message === "round-column.stale") setStatus("roundColumnStale");
      else if (failure instanceof Error && failure.message === "slab-recess.depth") setStatus("slabCutDepthInvalid");
      else if (failure instanceof Error && failure.message.startsWith("slab-removal.")) setStatus("slabRemoveUnavailable");
      else if (failure instanceof Error && failure.message === "slab-cut.outside") setStatus("slabCutOutside");
      else if (failure instanceof Error && failure.message === "slab-cut.overlap") setStatus("slabCutOverlap");
      else if (failure instanceof Error && failure.message.startsWith("slab-cut.")) setStatus("slabCutUnavailable");
      else if (failure instanceof Error && (failure.message.startsWith("door.") || failure.message.startsWith("window."))) setStatus("doorUnavailable");
      else if (failure instanceof Error && (failure.message.startsWith("opening-remove.") ||
        ["delete.fill", "delete.inbound", "delete.relation-inbound", "delete.membership", "delete.occurrence"].includes(failure.message))) setStatus("deleteBlocked");
      else if (failure instanceof Error && ["property.shared-set", "property.inherited-set", "property.ambiguous-set"].includes(failure.message)) setStatus("propertySetUnavailable");
      else if(failure instanceof Error&&failure.message==="directrix.stale")setStatus("directrixStale");
      else if(failure instanceof Error&&failure.message==="directrix.unavailable")setStatus("directrixUnavailable");
      else if(failure instanceof Error&&failure.message==="axis.unsupported")setStatus("axisUnsupported");
      else if(failure instanceof Error&&failure.message==="axis.empty")setStatus("axisEmpty");
      else if(failure instanceof Error&&failure.message==="axis.limit")setStatus("axisLimit");
      else if(failure instanceof Error&&failure.message==="axis.stale")setStatus("axisStale");
      else if(failure instanceof Error&&failure.message==="axis.failed")setStatus("axisFailed");
      else setStatus("error", failure instanceof Error ? failure.message : String(failure));
    }
  } finally {
    if (operation?.controller === controller) {
      const returnFocus = document.activeElement === cancel;
      operation = undefined;
      updateControls();
      if (returnFocus && (document.activeElement === cancel || document.activeElement === document.body)) {
        const target = focusOrigin instanceof HTMLElement && focusOrigin.isConnected && focusOrigin !== cancel && focusOrigin !== document.body ? focusOrigin : file;
        target.focus({preventScroll:true});
        if (document.activeElement !== target) file.focus({preventScroll:true});
      }
    }
  }
}

async function frameModel(meshes: IfcTriangleMesh[], control: IfcIoControl): Promise<Pick<Preview, "center" | "radius" | "work" | "bounds" | "meshBounds" | "productBounds">> {
  const meshBounds = new Map<IfcTriangleMesh, MeshBounds>();
  const productBounds = new Map<string, MeshBounds>();
  const total = meshes.reduce((count, mesh) => count + mesh.positions.length, 0);
  if (!total) return { center: [0, 0, 0], radius: 1, work: 0, bounds: { min: [0, 0, 0], max: [0, 0, 0] }, meshBounds, productBounds };
  const work = meshes.reduce((count, mesh) => count + mesh.indices.length / 3, total);
  const low = [Infinity, Infinity, Infinity], high = [-Infinity, -Infinity, -Infinity];
  let completed = 0;
  for (const mesh of meshes) {
    if (!mesh.positions.length) continue;
    const min: Point = [Infinity, Infinity, Infinity], max: Point = [-Infinity, -Infinity, -Infinity];
    for (const point of mesh.positions) {
      for (let axis = 0; axis < 3; axis++) {
        min[axis] = Math.min(min[axis]!, point[axis]!);
        max[axis] = Math.max(max[axis]!, point[axis]!);
      }
      if (++completed % 1024 === 0) await ifcCheckpoint(control, "prototype-preview", completed, total);
    }
    meshBounds.set(mesh, { min, max });
    const productId = String(mesh.productId ?? mesh.entityId);
    const previous = productBounds.get(productId);
    productBounds.set(productId, previous ? {
      min: [Math.min(min[0], previous.min[0]), Math.min(min[1], previous.min[1]), Math.min(min[2], previous.min[2])],
      max: [Math.max(max[0], previous.max[0]), Math.max(max[1], previous.max[1]), Math.max(max[2], previous.max[2])],
    } : { min, max });
    for (let axis = 0; axis < 3; axis++) {
      low[axis] = Math.min(low[axis]!, min[axis]!);
      high[axis] = Math.max(high[axis]!, max[axis]!);
    }
  }
  const midpoint = (axis: number) => low[axis]! / 2 + high[axis]! / 2;
  const halfSpan = (axis: number) => high[axis]! / 2 - low[axis]! / 2;
  return { center: [midpoint(0), midpoint(1), midpoint(2)], radius: Math.max(halfSpan(0), halfSpan(1), halfSpan(2), 5e-10), work, bounds: { min: low as Point, max: high as Point }, meshBounds, productBounds };
}

function retainGlobalId(index: Map<string, string | string[]>, globalId: string | undefined, id: string): void {
  if (!globalId) return;
  const prior = index.get(globalId);
  if (Array.isArray(prior)) prior.push(id);
  else index.set(globalId, prior === undefined ? id : [prior, id]);
}

async function prepareEntities(snapshot: IfcSnapshot, control: IfcIoControl): Promise<Pick<Model, "entities" | "entityOrder" | "entitiesByGlobalId" | "hasTextureMaps" | "hasGrid" | "openingHosts" | "slabOpenings">> {
  const entities = new Map<string, EntitySlot>();
  const entityOrder: string[] = [];
  const entitiesByGlobalId = new Map<string, string | string[]>();
  let hasTextureMaps = false, hasGrid = false;
  const openingHosts = new Map<string, string | null>();
  for (let ordinal = 0; ordinal < snapshot.entities.length; ordinal++) {
    if (ordinal > 0 && ordinal % 1024 === 0) await ifcCheckpoint(control, "prototype-preview", ordinal, snapshot.entities.length);
    const item = snapshot.entities[ordinal]!;
    if (item.name === "IFCINDEXEDTRIANGLETEXTUREMAP") hasTextureMaps = true;
    if (item.name === "IFCGRID") hasGrid = true;
    if (item.name === "IFCRELVOIDSELEMENT" && item.args[5]?.kind === "reference") {
      const opening = String(item.args[5].value);
      const host = item.args[4];
      openingHosts.set(opening, openingHosts.has(opening) || host?.kind !== "reference" ? null : String(host.value));
    }
    if (!ifcIsSubtype(item.name, "IFCROOT")) continue;
    const fields = new Map<TextField, TextSlot>();
    const attributes = ifcAttributeDeclarations(item.name) ?? [];
    const guidIndex = attributes.findIndex(attribute => attribute.name.toUpperCase() === "GLOBALID" && !attribute.derived);
    const guid = item.args[guidIndex];
    const globalId = guid?.kind === "string" && /^[0-3][0-9A-Za-z_$]{21}$/u.test(guid.value) ? guid.value : undefined;
    for (let index = 0; index < Math.min(item.args.length, attributes.length); index++) {
      const declaration = attributes[index]!;
      const key = textFields.get(declaration.name.toUpperCase());
      const value = item.args[index];
      if (!key || declaration.derived || !value || (value.kind !== "string" && !(declaration.optional && value.kind === "unset"))) continue;
      if (key === "longName" && (item.complex?.length || (item.name !== "IFCPROJECT" && !ifcIsSubtype(item.name, "IFCSPATIALELEMENT")) ||
          !declaration.optional || declaration.typeExpr.kind !== "named" || declaration.typeExpr.name !== "IFCLABEL" ||
          attributes.some((candidate, other) => other !== index && candidate.name.toUpperCase() === "LONGNAME"))) continue;
      fields.set(key, { index, domain: declaration.typeExpr, optional: declaration.optional, value: value.kind === "string" ? value.value : undefined });
    }
    if (!fields.size) continue;
    const id = String(item.id);
    const typeProduct = ifcIsSubtype(item.name, "IFCTYPEPRODUCT");
    entities.set(id, { id: item.id, globalId, typeName: item.name, fields, typeProduct });
    entityOrder.push(id);
    retainGlobalId(entitiesByGlobalId, globalId, id);
  }
  const slabOpenings = new Map<string, string[]>();
  let openingOrdinal = 0;
  for (const [opening, host] of openingHosts) {
    if (++openingOrdinal % 1024 === 0) await ifcCheckpoint(control, "prototype-openings", openingOrdinal, openingHosts.size);
    if (!host || entities.get(host)?.typeName !== "IFCSLAB" || entities.get(opening)?.typeName !== "IFCOPENINGELEMENT") continue;
    const group = slabOpenings.get(host) ?? [];
    group.push(opening); slabOpenings.set(host, group);
  }
  return { entities, entityOrder, entitiesByGlobalId, hasTextureMaps, hasGrid, openingHosts, slabOpenings };
}

async function productMeshes(meshes: IfcTriangleMesh[], control: IfcIoControl): Promise<Model["productMeshes"]> {
  const products: Model["productMeshes"] = new Map();
  for (const [index, mesh] of meshes.entries()) {
    if (index % 1024 === 0) await ifcCheckpoint(control, "prototype-preview", index, meshes.length);
    if (mesh.productId === undefined) continue;
    const id = String(mesh.productId);
    products.set(id, products.has(id) ? null : mesh);
  }
  return products;
}


function texturePreviewSource(original:Blob,control:OperationControl,history?:IfcEditHistory,known?:string,changedRecords?:ReadonlySet<bigint>,pending?:IfcCandidateSource):TexturePreviewSource{
 return createIfcTexturePreviewSource(async()=>{
  const limit=4*1024*1024;
  if(original.size>limit)return;
  const text=known??await readIfcUtf8(original.stream(),original.size,control);
  if(!history)return pending?undefined:text;
  if(!history.canUndo&&!pending)return text;
  const plan=await planIfc4x3SourceHistory(history,control,pending);
  if(!plan)return;
  const edits=await inspectIfc4x3Source(text,plan,control,validateSourceScalar);
  const patched=edits&&await spliceIfc4x3SourceBlob(original,text,edits,control);
  if(patched&&patched.size<=limit)return readIfcUtf8(patched.stream(),patched.size,control);
 },changedRecords);
}

async function preparePlacedPreview(snapshot: IfcSnapshot, textured: boolean, control: OperationControl, maxWork?: number, textureSource?: TexturePreviewSource) {
  const geometryControl = {
    ...control,
    progress: (event: Parameters<NonNullable<IfcIoControl["progress"]>>[0]) =>
      control.progress?.({ ...event, phase: "prototype-geometry" }),
    ...(maxWork === undefined ? {} : { booleanEvaluation: { maxWork } }),
  };
  geometryControl.progress({phase:"prototype-geometry",completed:0,total:0});
  return finishPlacedPreview(snapshot,await extractIfc4x3Triangles(snapshot,geometryControl),textured,control,textureSource);
}


 async function finishPlacedPreview(snapshot:IfcSnapshot,geometry:Awaited<ReturnType<typeof extractIfc4x3Triangles>>,textured:boolean,control:OperationControl,textureSource?:TexturePreviewSource) {
  geometry=await addProvedAdvancedSolids(snapshot,geometry,control,textureSource);
  const meshes = geometry.artifact ?? [];
  const framing = await frameModel(meshes, control);
  const texture = textured ? await prepareTextures(snapshot, meshes, control,textureSource) : undefined;
  const products = await productMeshes(meshes, control);
  control.signal.throwIfAborted();
  const view: Preview = { meshes, ...framing, textures: texture?.textures, texture,
    findings: [...geometry.diagnostics, ...(texture?.findings ?? [])] };
  return { view, products };
}

async function applyModelVisibility(view: Preview, products: Model["productMeshes"], entities: Model["entities"], requested: ReadonlySet<string> | undefined, control: OperationControl): Promise<ModelVisibility | undefined> {
  if (!requested?.size) return;
  const hidden = new Set<string>();
  for (const id of requested) if (products.has(id) || entities.get(id)?.typeName === "IFCGRID") hidden.add(id);
  if (!hidden.size) return;
  const meshes: IfcTriangleMesh[] = [];
  let work = 0, bounds: MeshBounds | undefined, complete = true;
  for (const [index, mesh] of view.meshes.entries()) {
    if (index % 1024 === 0) await ifcCheckpoint(control, "preview-visibility", index, view.meshes.length);
    if (mesh.productId !== undefined && hidden.has(String(mesh.productId))) continue;
    meshes.push(mesh);
    work += mesh.positions.length + mesh.indices.length / 3;
    const part = view.meshBounds.get(mesh);
    if (!part) { if (mesh.positions.length) complete = false; continue; }
    let valid = true;
    for (let axis = 0; axis < 3; axis++) if (!Number.isFinite(part.min[axis]) || !Number.isFinite(part.max[axis]) || part.min[axis]! > part.max[axis]!) { valid = false; break; }
    if (!valid) { complete = false; continue; }
    if (!bounds) bounds = { min: [...part.min], max: [...part.max] };
    else for (let axis = 0; axis < 3; axis++) {
      bounds.min[axis] = Math.min(bounds.min[axis]!, part.min[axis]!);
      bounds.max[axis] = Math.max(bounds.max[axis]!, part.max[axis]!);
    }
  }
  control.signal.throwIfAborted();
  return { hidden, view: { ...view, meshes, work, bounds: complete && bounds ? bounds : view.bounds } };
}

function changeVisibility(current: Model, requested: ReadonlySet<string>): void {
  const origin = document.activeElement === hideSelection ? hideSelection : document.activeElement === showHidden ? showHidden : undefined;
  const source = current.source, selected = committedEntity;
  let moved = false;
  const noteInteraction = (event: Event) => { if (event.isTrusted && event.target !== origin) moved = true; };
  if (origin) for (const type of ["pointerdown", "keydown", "focusin"]) document.addEventListener(type, noteInteraction, true);
  void operate("changingVisibility", async control => {
    const placed = current.placed;
    const filtered = await applyModelVisibility(placed, current.productMeshes, current.entities, requested, control);
    control.signal.throwIfAborted();
    if (model !== current || current.source !== source || current.placed !== placed) return;
    current.visibility = requested.size ? { hidden: requested, view: filtered?.view ?? placed } : undefined;
    resetMeasurement(!measurementAvailable());
    scheduleSectionDraw();
  }).finally(() => {
    if (!origin) return;
    for (const type of ["pointerdown", "keydown", "focusin"]) document.removeEventListener(type, noteInteraction, true);
    const active = document.activeElement;
    if (moved || model !== current || current.source !== source || committedEntity !== selected || operation || (active !== document.body && active !== origin)) return;
    const restoreOrigin = origin.isConnected && !origin.disabled && !origin.hidden;
    const bodyAvailable = origin === hideSelection && !selectedPreviewButton.disabled && !selectedPreviewButton.hidden;
    const target = restoreOrigin ? origin : bodyAvailable ? selectedPreviewButton : !hideSelection.disabled ? hideSelection : canvas;
    target.focus({preventScroll:true});
  });
}

hideSelection.onclick = () => {
  const current = model;
  if (!current || hideSelection.disabled) return;
  const id = entity.value, hidden = new Set(current.visibility?.hidden);
  if (hidden.has(id)) hidden.delete(id);
  else hidden.add(id);
  changeVisibility(current, hidden);
};
showHidden.onclick = () => {
  if (model && !showHidden.disabled) changeVisibility(model, new Set());
};

refineOpenings.onclick = () => {
  const current = model;
  const source = current?.source;
  if (!current || source?.edition !== "IFC4X3_ADD2" || refineOpenings.hidden || refineOpenings.disabled) return;
  const restoreFocus = document.activeElement === refineOpenings;
  void operate("refiningOpenings", async control => {
    const retainedHistory=source.history,retainedSnapshot=source.snapshot,previous=current.placed,previousIsolation=current.isolation,previousVisibility=current.visibility,previousSpatial=current.spatial,previousSelection=entity.value,revision=retainedHistory?.revision;
    const snapshot = retainedHistory ? await retainedHistory.readSnapshot(editControl(control)) : retainedSnapshot;
    if (!snapshot) throw Error("The opening preview source is unavailable");
    const maxWork = Math.min(32_000_000, (current.openingWork ?? 4_000_000) * 2);
    const { view, products } = await preparePlacedPreview(snapshot, current.hasTextureMaps, control, maxWork,texturePreviewSource(current.original,control,retainedHistory));
    const visibility = await applyModelVisibility(view, products, current.entities, current.visibility?.hidden, control);
    const isolated = previousIsolation
      ? await deriveIsolationPreview(current,visibility?.view??view,products,previousIsolation.id,control)
      : undefined;
    const previousFailures=new Set(previous.findings.filter(f=>f.code==="geometry.opening-subtraction").flatMap(f=>f.entityIds.map(String)));
    for(let i=0;i<view.findings.length;i++){
      if(i%1024===0)await ifcCheckpoint(control,"opening-refine-check",i,view.findings.length);
      const finding=view.findings[i]!;
      if(finding.code==="geometry.opening-subtraction" && finding.entityIds.length && !previousFailures.has(String(finding.entityIds[0])))throw Error("A previously completed opening could not be retained");
    }
    for(let i=0;i<snapshot.entities.length;i++){
      if(i%1024===0)await ifcCheckpoint(control,"opening-refine-check",i,snapshot.entities.length);
      const relation=snapshot.entities[i]!,host=relation.args[4];
      if(relation.name!=="IFCRELVOIDSELEMENT"||host?.kind!=="reference"||previousFailures.has(String(relation.id)))continue;
      const id=String(host.value);
      if(current.productMeshes.get(id)&&!products.get(id))throw Error("A previously completed opening preview could not be retained");
    }
    control.signal.throwIfAborted();
    if(model!==current||current.source!==source||source.history!==retainedHistory||source.snapshot!==retainedSnapshot||retainedHistory?.revision!==revision||current.placed!==previous||current.isolation!==previousIsolation||current.visibility!==previousVisibility||current.spatial!==previousSpatial||entity.value!==previousSelection)throw Error("The opening preview is no longer current");
    current.placed = view;
    current.productMeshes = products;
    current.visibility = visibility;
    current.openingWork = maxWork;
    if(previousIsolation&&isolated)current.isolation={...previousIsolation,view:{...isolated,center:previousIsolation.view.center,radius:previousIsolation.view.radius}};
    const offset = sectionOffset.value;
    setSectionRange();
    if (sectionEnabled.checked) sectionOffset.value = offset;
    scheduleSectionDraw();
  }).then(() => {
    const active = document.activeElement;
    if (!restoreFocus || model !== current || current.source !== source ||
      (active !== document.body && active !== refineOpenings)) return;
    if (refineOpenings.hidden || refineOpenings.disabled) canvas.focus();
    else refineOpenings.focus({ preventScroll: true });
  });
};

const replaceModel = document.createElement("dialog");
replaceModel.id = "replace-model";
replaceModel.setAttribute("role", "alertdialog");
replaceModel.setAttribute("aria-labelledby", "replace-model-title");
replaceModel.setAttribute("aria-describedby", "replace-model-message");
const replaceTitle = document.createElement("h2");
replaceTitle.id = "replace-model-title";
const replaceMessage = document.createElement("p");
replaceMessage.id = "replace-model-message";
const replaceKeep = document.createElement("button");
replaceKeep.type = "button";
replaceKeep.id = "replace-model-keep";
replaceKeep.autofocus = true;
const replaceConfirm = document.createElement("button");
replaceConfirm.type = "button";
replaceConfirm.id = "replace-model-confirm";
replaceModel.append(replaceTitle, replaceMessage, replaceKeep, replaceConfirm);
document.body.append(replaceModel);
let pendingReplacement: { current: Model; edit: object; textEpoch: number; draftEpoch:number; draft:DiagnosticDraftSnapshot; documentText:string; selected:string; view:Preview|undefined; generation:number; language:Locale; read: (control: OperationControl) => Promise<OpenInput | undefined>; origin: HTMLElement } | undefined;
function keepReplacement(): void {
 const pending = pendingReplacement;
 pendingReplacement = undefined;
 if (replaceModel.open) replaceModel.close();
 const origin = pending?.origin;
 if (origin?.isConnected && !("disabled" in origin && origin.disabled)) origin.focus();
 else canvas.focus();
}
replaceKeep.onclick = keepReplacement;
replaceModel.addEventListener("cancel", event => { event.preventDefault(); keepReplacement(); });
replaceModel.addEventListener("close", () => { if (!replaceModel.open && pendingReplacement) keepReplacement(); });
replaceConfirm.onclick = () => {
 const pending = pendingReplacement;
 pendingReplacement = undefined;
 replaceModel.close("replace");
 const draft=captureDiagnosticDraft();
  if (pending && model === pending.current && editIdentity === pending.edit && textDraftEpoch === pending.textEpoch && diagnosticDraftEpoch===pending.draftEpoch && !!draft && sameDiagnosticDraft(pending.draft,draft) && documentName.value===pending.documentText && entity.value===pending.selected && (pending.current.typePreview?.view??placedPreview(pending.current))===pending.view && pickGeneration===pending.generation && locale===pending.language && !diagnosticDialog.open && !draftChooser.open && !recoveryPanel.isOpen() && (!operation||operation.kind==="opening"&&operation.controller.signal.aborted)) void openSource(pending.read);
  else if(pending?.origin.isConnected)pending.origin.focus();
};
function replacementAvailable(language: typeof locale): language is NonNullable<typeof locale> {
 return !!language && !diagnosticDialog.open && !draftChooser.open && !recoveryPanel.isOpen() && !replaceModel.open && (!operation || operation.kind === "opening");
}
function requestReplacement(read: (control: OperationControl) => Promise<OpenInput | undefined>, origin: HTMLElement): void {
 if (!replacementAvailable(locale)) return;
 if (operation?.kind === "opening") operation.controller.abort();
 if (!model) { void openSource(read); return; }
  if (!acceptedEdits && !hasPendingTextEdit() && !diagnosticDraftPending(model)) { void openSource(read); return; }
  const initialDraft=captureDiagnosticDraft(),documentText=documentName.value;
  if(!initialDraft||documentText.length>diagnosticDraftLimit){setStatus("draftReplacementLimit");return;}
  const current=model,edit=editIdentity,selected=entity.value,view=current.typePreview?.view??placedPreview(current),generation=pickGeneration,language=locale,opening=operation;
  replaceModel.returnValue = "";
  replaceModel.showModal();
  replaceKeep.focus();
  const draft=captureDiagnosticDraft();
  if(!replaceModel.open||pendingReplacement||model!==current||editIdentity!==edit||entity.value!==selected||(current.typePreview?.view??placedPreview(current))!==view||pickGeneration!==generation||locale!==language||documentName.value!==documentText||!draft||!sameDiagnosticDraft(initialDraft,draft)||diagnosticDialog.open||draftChooser.open||recoveryPanel.isOpen()||(operation&&!(operation===opening&&operation.kind==="opening"&&operation.controller.signal.aborted))){
   if(replaceModel.open)replaceModel.close();
   if(origin.isConnected&&!("disabled" in origin&&origin.disabled))origin.focus();else canvas.focus();
   return;
  }
  pendingReplacement={current,edit,textEpoch:textDraftEpoch,draftEpoch:diagnosticDraftEpoch,draft,documentText,selected,view,generation,language,read,origin};
}

function publishOpen(next: Omit<Model, "extrusionByProduct" | "extrusionByItem" | "stationByProduct" | "stationByPoint" | "diskByProduct" | "diskByItem" | "placementByProduct" | "placementByPoint" | "propertiesByProduct" | "propertyById">, recoverySeed: readonly unknown[], draftCamera?: Camera): void {
  clearDepthDraft();
  earlierProperties.update(undefined, locale, true);
  if (model && model.source.edition !== "IFC4X3_ADD2") model.source.session.close();
  propertySelector.replaceChildren();
  committedProperty = "";
  reflectProperty(undefined);
  dirtySelectionForms.clear();
  updateAcceptedEdits(false);
  editIdentity = {};
  model = { ...next, extrusionByProduct: new Map(), extrusionByItem: new Map(), stationByProduct:new Map(), stationByPoint:new Map(), diskByProduct:new Map(), diskByItem:new Map(), placementByProduct: new Map(), placementByPoint: new Map(), propertiesByProduct: new Map(), propertyById: new Map() };
  replaceRecoveryCapture(model, recoverySeed);
  spatialParent = "";
  spatialPage = 0;
  spatialRows.replaceChildren();
  setSpatialVisibility(false);
  resetSection();
  resetMeasurement(true);
  Object.assign(camera, draftCamera ?? initialCamera);
  const displayEdition = next.source.edition === "IFC4X3_ADD2" ? "IFC 4.3" : next.source.edition;
  element("edition-title").textContent = displayEdition;
  document.title = displayEdition;
  documentFilename.textContent = next.filename;
  documentFilename.hidden = false;
  const fileName = next.fileName?.[0];
  showLoadedDocumentName(fileName?.kind === "string" ? fileName.value : "");
  wallForm.reset();
  showPrismStoreys(next.prismStoreys, "");
  prismDrafts.clear();
  activePrism = "wall";
  showPrism();
  wallAuthoring.open = false;
  openingOwner = undefined;
  openingRead = undefined;
  slabOpeningRead = undefined;
  openingRevision = undefined;
  slabCutOwner = undefined;
  slabCutRevision = undefined;
  slabCutRead = undefined;
  slabCutForm.reset();
  slabCut.open = false;
  fillingDepthOwner = undefined;
  fillingDepthRevision = undefined;
  fillingDepthRead = undefined;
  fillingDepthForm.reset();
  fillingDepth.open = false;
  openingForm.reset();
  openingFillingForm.reset();
  openingFilling.open = false;
  openingAuthoring.open = false;
  duplicateWallForm.reset();
  duplicateWall.open = false;
  deleteOccurrence.open = false;
  propertyCreateOwner = "";
  propertyCreateForm.reset();
  propertyCreate.open = false;
  searchGeneration++;
  searchPending = false;
  lastTextSearch = undefined;
  search.value = "";
  matched = next.entityOrder;
  entityPage = 0;
  showEntityPage(next.entityOrder[0]);
  readEntity(true);
  scheduleDraw();
}

function showOpenedDraft(input: OpenInput): void {
  showDraft(input.draft && !input.recovery ? "draftRestored" : undefined);
  if (input.recovery) {
    updateAcceptedEdits(true);
    recoveryPanel.showState("restored");
  }
}

async function openSource(read: (control: OperationControl) => Promise<OpenInput | undefined>): Promise<void> {
  await operate("opening", async control => {
    try {
    const input = await read(control);
    if (!input) return;
    control.signal.throwIfAborted();
    const { draft } = input;
    if (input.text === undefined && input.original === undefined) throw new Error("Missing IFC source");
    const original = input.original ?? new Blob([input.text!]);
    let edition: Awaited<ReturnType<typeof detectIfcEditionAsync>>;
    try { edition = await detectIfcEditionAsync(original, control); }
    catch (failure) {
      if (control.signal.aborted) throw failure;
      if (failure instanceof IfcWorkerLivenessError)throw failure;
      if (failure instanceof IfcEditionDetectError && failure.reason === "encoding") throw new IfcUtf8Error();
      if (input.text === undefined) await readIfcUtf8(original.stream(), original.size, control);
      throw failure;
    }
    if (draft && draft.edition !== edition) throw new Error("The draft edition does not match the retained IFC");
    const filename = input.filename ?? "model.ifc";
    const binding = input.binding ?? { documentId: crypto.randomUUID(), expectedHead: null, loadedRevision: null };
    if (edition !== "IFC4X3_ADD2") {
      const session = new EditionSession(edition, original, draft ? readEditionDraftCommands(draft.commands) : []);
      try {
        const outcome = await session.open(control);
        const entities = new Map<string, EntitySlot>();
        const entityOrder: string[] = [];
        const entitiesByGlobalId = new Map<string, string | string[]>();
        for (const [index, row] of outcome.entities.entries()) {
          if (index % 1024 === 0) await ifcCheckpoint(control, "prototype-preview", index, outcome.entities.length);
          const key = String(row.id);
          const fields = new Map<TextField, TextSlot>([["name", { index: -1, editable: row.editable, optional: row.optional, value: row.name }], ["description", { index: -1, editable: row.descriptionEditable, optional: row.descriptionOptional, value: row.description }]]);
          if (row.objectTypeEditable) fields.set("objectType", { index: -1, editable: true, optional: false, value: row.objectType });
          if (row.tagEditable) fields.set("tag", { index: -1, editable: true, optional: true, value: row.tag });
          if (row.longNameEditable) fields.set("longName", { index: -1, editable: true, optional: true, value: row.longName });
          entities.set(key, { id: row.id, globalId: row.globalId, typeName: row.typeName, typeProduct: false, columnDepthSimple:row.columnDepthSimple===true, materialType: row.materialType === true, materialOccurrence: row.materialOccurrence === true, fields });
          entityOrder.push(key);
          retainGlobalId(entitiesByGlobalId, row.globalId, key);
        }
        const framing = await frameModel(outcome.meshes, control);
        const products = await productMeshes(outcome.meshes, control);
        control.signal.throwIfAborted();
        const source = { edition, session, filename, metresPerUnit: outcome.metresPerUnit, declaredSiLength: outcome.declaredSiLength };
        const placed = { meshes: outcome.meshes, findings: outcome.findings, limited: outcome.limited, ...framing };
        const fileName: IfcValue[] | undefined = outcome.fileName === undefined ? undefined : [{ kind: "string", value: outcome.fileName }];
        publishOpen({ source, placed, entities, entityOrder, entitiesByGlobalId, hasTextureMaps: false, hasGrid:false, fileName, productMeshes: products, original, filename, binding }, draft?.commands ?? [], draft?.camera);
        showOpenedDraft(input);
      } catch (failure) {
        session.close();
        throw failure;
      }
      return;
    }
    const text = input.text ?? await readIfcUtf8(original.stream(), original.size, control);
    let projecting=false;
    const prepared=draft?.commands.length?undefined:await readIfc4x3WorkerPreview(text,{
      ...control,progress:event=>{
        if(!projecting&&event.phase==="native-shape"){projecting=true;setStatus("preview");}
        const transferring=event.phase==="snapshot-planning"||event.phase==="snapshot-transfer";
        control.progress?.(projecting&&!transferring?{...event,phase:"prototype-geometry"}:event);
      },
    }).catch(error=>{
      if(error instanceof IfcWorkerLivenessError)throw error;
      if(!(error instanceof IfcWorkerUnavailableError))throw error;
      control.signal.throwIfAborted();
      return undefined;
    });
    const initial=prepared?.snapshot??await parseIfc4x3Step(text,control);
    const history=draft?await replayIfcDraft(initial,draft.commands,control):undefined;
    const snapshot=history?await history.readSnapshot(editControl(control)):initial;
    control.signal.throwIfAborted();
    setStatus("preview");
    const previewControl: OperationControl = {
      ...control, progress: event => control.progress?.({ ...event, phase: event.phase === "prototype-geometry" ? event.phase : "prototype-preview" }),
    };
    const { entities, entityOrder, entitiesByGlobalId, hasTextureMaps, hasGrid, openingHosts, slabOpenings } = await prepareEntities(snapshot, previewControl);
    const prismStoreys = await preparePrismStoreys(snapshot, previewControl);
    const textureSource=texturePreviewSource(original,previewControl,history,text);
    let {view:placed,products}=prepared
      ? await finishPlacedPreview(snapshot,prepared.geometry,hasTextureMaps,previewControl,textureSource)
      : await preparePlacedPreview(snapshot,hasTextureMaps,previewControl,undefined,textureSource);
    if(draft&&history&&placed.findings.some(f=>f.code==="geometry.unsupported-product"&&f.message==="Error: boolean-degenerate-triangle")){
      let restoredText:string|undefined;
      if(!history.canUndo)restoredText=text;
      else{
        const plan=await planIfc4x3SourceHistory(history,control);
        if(plan){const edits=await inspectIfc4x3Source(text,plan,control,validateSourceScalar),patched=edits&&await spliceIfc4x3SourceBlob(original,text,edits,control);if(patched)restoredText=await readIfcUtf8(patched.stream(),patched.size,control);}
      }
      if(restoredText!==undefined&&restoredText.length<=IFC_SOURCE_IDENTITY_MAX_UNITS){const expectedIdentity=await ifcSourceIdentity(restoredText,control.signal);
        const candidate=await readIfc4x3WorkerPreview(restoredText,{...control,sourceIdentity:true}).catch(error=>{if(!(error instanceof IfcWorkerUnavailableError))throw error;control.signal.throwIfAborted();return undefined;});
        if(candidate&&candidate.sourceIdentity===expectedIdentity&&await runIfcEditAsync(equalIfcValueSteps(snapshot,candidate.snapshot),editControl(control)))({view:placed,products}=await finishPlacedPreview(snapshot,candidate.geometry,hasTextureMaps,previewControl,{read:async()=>restoredText}));
      }
    }

    const source: ModelSource = history ? { edition, history } : { edition, snapshot };
    publishOpen({ source, placed, entities, entityOrder, entitiesByGlobalId, hasTextureMaps, hasGrid, openingHosts, slabOpenings, fileName: snapshot.header.fileName, productMeshes: products, prismStoreys, original, filename, binding }, draft?.commands ?? [], draft?.camera);
    showOpenedDraft(input);
    } catch(error) {if(error instanceof IfcWorkerLivenessError&&!control.signal.aborted&&operation?.controller.signal===control.signal)retryImportRead=read;throw error;}
  });
}

sample.onclick = () => requestReplacement(async control => {
  const sample=new URL("./wall.ifc",import.meta.url);
  const version=document.documentElement.dataset.ifcSampleVersion;
  if(version)sample.searchParams.set("v",version);
  const response = await fetch(sample, { signal: control.signal });
  if (!response.ok || !response.body) throw new Error("HTTP " + response.status);
  return { text: await readIfcUtf8(response.body, 0, control), filename: "wall.ifc" };
}, sample);
newEdition.onchange = updateControls;
newDocument.onclick = () => {
  const edition = newEdition.value;
  const createdAt = new Date();
  if (isIfcEdition(edition)) requestReplacement(async () => ({ text: createBlankIfc(edition, createdAt) }), newDocument);
};
function openFile(source: File, origin: HTMLElement = file): void {
  requestReplacement(async control => {
    const opened = await unwrapIfcFile(source, source.name, control);
    return { original: opened.source, filename: opened.name };
  }, origin);
}

file.onchange = () => {
  const selected = file.files?.[0];
  file.value = "";
  if (selected) openFile(selected);
};
const acceptsFileDrop = () => replacementAvailable(locale);
window.addEventListener("dragover", event => {
  const transfer = event.dataTransfer;
  if (!transfer?.types.includes("Files")) return;
  event.preventDefault();
  const allowed = acceptsFileDrop();
  transfer.dropEffect = allowed ? "copy" : "none";
  dropOverlay.hidden = !allowed;
});
window.addEventListener("dragleave", event => {
  if (!event.relatedTarget) dropOverlay.hidden = true;
});
window.addEventListener("dragend", () => { dropOverlay.hidden = true; });
window.addEventListener("drop", event => {
  dropOverlay.hidden = true;
  const files = event.dataTransfer?.files;
  if (!files?.length) return;
  event.preventDefault();
  if (!acceptsFileDrop()) return;
  if (files.length === 1) openFile(files[0]!, document.activeElement instanceof HTMLElement && document.activeElement !== document.body ? document.activeElement : sample);
  else setStatus("dropSingle");
});
const draftPageSize = 20;
let documentPage: Metadata[] = [];
let documentNext: DocumentCursor | null = null;
let selectedDocument: Metadata | undefined;
let revisionPage: Metadata[] = [];
let chooserBusy = false;
let documentCursors: (DocumentCursor | null)[] = [null];
let revisionCursors: (number | null)[] = [null];
function chooserControls(): void {
  draftDocuments.disabled = chooserBusy;
  draftDocumentsPrevious.disabled = chooserBusy || documentCursors.length === 1;
  draftRevisionsPrevious.disabled = chooserBusy || revisionCursors.length === 1;
  draftRevisions.disabled = chooserBusy || !selectedDocument;
  draftDocumentsNext.disabled = chooserBusy || !documentNext;
  draftRevisionsNext.disabled = chooserBusy || revisionPage.length < draftPageSize || revisionPage.at(-1)?.revision === 1;
  draftOpen.disabled = chooserBusy || !selectedDocument || !draftRevisions.value;
}
function draftOptions(select: HTMLSelectElement, rows: Metadata[]): void {
  select.replaceChildren();
  for (const row of rows) {
    const option = document.createElement("option");
    option.value = select === draftDocuments ? row.documentId : String(row.revision);
    option.textContent = row.filename + " · " + row.edition + " · #" + row.revision + " · " + new Date(row.createdAtMs).toLocaleString(locale);
    select.append(option);
  }
  select.selectedIndex = -1;
}
function browse(task: (control: OperationControl) => Promise<void>): void {
  if (!locale || chooserBusy || operation) return;
  chooserBusy = true;
  chooserControls();
  draftChooserStatus.textContent = labels[locale].draftLoading;
  void operate("draftBrowsing", async control => {
    try {
      await task(control);
      control.signal.throwIfAborted();
      draftChooserStatus.textContent = labels[locale!][documentPage.length ? "draftSelect" : "draftEmpty"];
    } catch (error) {
      if (!control.signal.aborted) draftChooserStatus.textContent = error instanceof Error ? error.message : String(error);
      throw error;
    } finally {
      chooserBusy = false;
      chooserControls();
    }
  });
}
function documentsPage(cursors: (DocumentCursor | null)[]): void {
  const before = cursors.at(-1)!;
  browse(async control => {
    const page = await listDocuments(draftPageSize, before, control.signal);
    control.signal.throwIfAborted();
    documentCursors = cursors;
    revisionCursors = [null];
    documentPage = page.documents;
    documentNext = page.next;
    selectedDocument = undefined;
    revisionPage = [];
    draftOptions(draftDocuments, documentPage);
    draftOptions(draftRevisions, revisionPage);
  });
}
function revisionsPage(cursors: (number | null)[]): void {
  const before = cursors.at(-1)!;
  const document = selectedDocument;
  if (!document) return;
  browse(async control => {
    const rows = await listDrafts(document.documentId, draftPageSize, before, control.signal);
    control.signal.throwIfAborted();
    if (selectedDocument !== document) return;
    revisionCursors = cursors;
    revisionPage = rows;
    draftOptions(draftRevisions, rows);
  });
}
draftResume.onclick = () => {
  if (!locale || replaceModel.open) return;
  draftChooser.showModal();
  documentCursors = [null];
  revisionCursors = [null];
  documentsPage([null]);
};
draftDocuments.onchange = () => {
  selectedDocument = documentPage.find(row => row.documentId === draftDocuments.value);
  revisionPage = [];
  draftOptions(draftRevisions, revisionPage);
  chooserControls();
  revisionCursors = [null];
  revisionsPage([null]);
};
draftRevisions.onchange = chooserControls;
draftDocumentsPrevious.onclick = () => documentsPage(documentCursors.slice(0, -1));
draftDocumentsNext.onclick = () => { if (documentNext) documentsPage([...documentCursors, documentNext]); };
draftRevisionsPrevious.onclick = () => revisionsPage(revisionCursors.slice(0, -1));
draftRevisionsNext.onclick = () => { const last = revisionPage.at(-1); if (last) revisionsPage([...revisionCursors, last.revision]); };
draftClose.onclick = () => draftChooser.close();
draftChooser.addEventListener("close", () => {
  if (operation?.kind === "draftBrowsing") operation.controller.abort();
  draftResume.focus();
});
function openSelectedDraft(): void {
  const document = selectedDocument;
  const revision = Number(draftRevisions.value);
  if (!document || !revision || !locale) return;

  const binding: DraftBinding = { documentId: document.documentId, expectedHead: document.revision, loadedRevision: revision };
  draftChooser.close();
  requestReplacement(async control => {
    const draft = await readDraft(binding.documentId, revision, captureIfcDraft, control.signal, ifcDraftStorageEncoding);
    if (!draft) throw new Error("Missing local draft revision");
    return { original: draft.source, filename: draft.filename, draft, binding };
  },draftResume);
}
draftOpen.onclick = openSelectedDraft;
function saveLocalDraft(copy: boolean): void {
  const current = model;
  if (!current) return;
  const originalBinding = current.binding;
  const savedEdit = editIdentity;
  const savedCamera = captureDraftCamera(camera);
  const binding = copy ? { documentId: crypto.randomUUID(), expectedHead: null, loadedRevision: null } : originalBinding;
  void operate("draftSaving", async control => {
    if (draftMessage !== "draftConflict") showDraft();
    const source = current.source;
    const commands = source.edition === "IFC4X3_ADD2"
      ? commandsFromIfcHistory(await source.history?.readEvents(editControl(control)) ?? [])
      : source.session.draftCommands();
    try {
      const saved = await appendDraft(binding.documentId, binding.expectedHead, { version: 1, edition: source.edition, source: current.original, filename: current.filename, commands, ...(savedCamera ? { camera: savedCamera } : {}) }, captureIfcDraft, Date.now(), control.signal, ifcDraftStorageEncoding,
        (completed, total) => control.progress?.({ phase: "draft-storage", completed, total }));
      if (model === current && current.binding === originalBinding) {
        current.binding = { documentId: saved.documentId, expectedHead: saved.revision, loadedRevision: saved.revision };
        if (editIdentity === savedEdit) {
          updateAcceptedEdits(false);
          replaceRecoveryCapture(current, commands);
        }
        showDraft("draftSaved");
      }
    } catch (error) {
      if (error instanceof DraftConflict) { showDraft("draftConflict"); return; }
      throw error;
    }
  });
}
draftSave.onclick = () => saveLocalDraft(false);
draftCopy.onclick = () => saveLocalDraft(true);
function commitSelection(target:string):void {
  if(target!==committedEntity)clearDepthDraft();
  showEntityPage(target);
  dirtySelectionForms.clear();
  pickGeneration++;
  if (model?.isolation && model.isolation.id !== entity.value) {
    closeIsolation(model);
    resetMeasurement();
    modelStatus();
  }
  if (model?.typePreview && model.typePreview.id !== entity.value) {
    closeTypePreview(model);
    modelStatus();
  }
  readEntity();
  scheduleDraw();
}
selectedPreviewButton.onclick=()=>{
 const origin=model,selected=committedEntity,restore=document.activeElement===selectedPreviewButton;
 let moved=false;
 const events=["pointerdown","keydown","focusin"] as const;
 const note=(event:Event)=>{if(event.isTrusted&&event.target!==selectedPreviewButton&&(event.type!=="focusin"||event.target!==document.body))moved=true;};
 if(restore)for(const type of events)document.addEventListener(type,note,true);
 void operate("previewing",async control=>{
 const owner=model,source=owner?.source,id=committedEntity,generation=pickGeneration,edit=editIdentity,view=owner?.placed;
 if(!owner||!source||source.edition==="IFC4X3_ADD2"||!view||!id||!needsSelectedBody(owner,id)||!canLoadSelectedBodyInView(owner,id))return;
 const visibility = owner.visibility;
 selectedPreviewStatus.textContent=locale==="de"?"Körper wird geladen …":"Loading body …";
 const fresh=()=>model===owner&&owner.source===source&&owner.placed===view&&committedEntity===id&&entity.value===id&&pickGeneration===generation&&editIdentity===edit&&owner.visibility===visibility&&canLoadSelectedBodyInView(owner,id);
 try{const result=await source.session.selectedPreview(BigInt(id),crypto.randomUUID(),control);control.signal.throwIfAborted();if(!fresh())throw Error("ifc.selected.stale");if(!result.meshes.length||result.meshes.some(mesh=>String(mesh.productId)!==id))throw Error("ifc.selected.invalid");
  const base = selectedPreviewBases.get(owner)?.base ?? view;
  const meshes = [...base.meshes, ...result.meshes];
  const revision=source.session.revision;
  const owned=visibility||owner.hasTextureMaps||!revision?'fallback':await publishSelectedOwned({base,meshes:result.meshes,product:id,current:()=>fresh()&&!control.signal.aborted&&!owner.hasTextureMaps&&source.session.revision===revision,checkpoint:completed=>ifcCheckpoint(control,"prototype-preview",completed,0),commit:(copies,framing,products)=>{selectedPreviewBases.set(owner,{base,product:id,edit});owner.placed={...base,...framing,meshes:copies,textures:undefined,texture:undefined,findings:[...base.findings,...result.findings]};owner.productMeshes=products;owner.visibility=undefined}});
  control.signal.throwIfAborted();
  if(owned==='stale'||!fresh()&&owned!=='published')throw Error("ifc.selected.stale");
  if(owned==='fallback'){
   const framing = await frameModel(meshes, control);
   const products = await productMeshes(meshes, control);
   const placed = { ...base, ...framing, meshes, findings: [...base.findings, ...result.findings] };
   const filtered = visibility && await applyModelVisibility(placed, products, owner.entities, visibility.hidden, control);
   const nextVisibility = visibility && { hidden: visibility.hidden, view: filtered?.view ?? placed };
   control.signal.throwIfAborted();
   if(!fresh())throw Error("ifc.selected.stale");
   selectedPreviewBases.set(owner, { base, product: id, edit });
   owner.placed = placed;
   owner.productMeshes = products;
   owner.visibility = nextVisibility;
  }
  selectedPreviewStatus.textContent = locale === "de" ? "Körper geladen." : "Body loaded.";
  modelStatus();
  scheduleDraw();
 }catch(error){selectedPreviewStatus.textContent=control.signal.aborted?(locale==="de"?"Laden abgebrochen.":"Loading cancelled."):(locale==="de"?"Körper konnte nicht geladen werden: ":"Could not load body: ")+(error instanceof IfcEditionResponseError?(locale==="de"?"Ungültige Antwort vom Vorschau-Worker. Bitte erneut versuchen.":"Invalid preview worker response. Try again."):error instanceof Error?error.message:String(error));}
 }).finally(()=>{
  if(restore)for(const type of events)document.removeEventListener(type,note,true);
  if(!restore||moved||operation||model!==origin||committedEntity!==selected)return;
  const active=document.activeElement;
  if(active!==document.body&&active!==selectedPreviewButton)return;
  const target=selectedPreviewButton.hidden?focusSelection:selectedPreviewButton;
  if(!target.disabled)target.focus({preventScroll:true});
 });
};
entity.onchange = () => {const target=entity.value;if(entity.value!==committedEntity){entity.value=committedEntity;if(entity.value!==committedEntity)showEntityPage(committedEntity);}++pickGeneration;requestOrdinarySelection(target,entity,()=>true);};
field.onchange = () => {const target=field.value;field.value=committedField;++pickGeneration;requestField(target);};
cancel.onclick = () => operation?.controller.abort();

const editControl = (control: OperationControl) => ({ signal: control.signal, onProgress: control.progress, yieldEvery: 256 });

materialButton.onclick = () => {
  const current = model;
  const source = current?.source;
  const selected = current?.entities.get(entity.value);
  if(current&&source?.edition==="IFC4"&&selected?.materialOccurrence&&!materialButton.disabled){
    if(materials.close())return;
    const key={model:current,selected:String(selected.id),revision:editIdentity,selectionIsType:false},token=crypto.randomUUID();
    void operate("inspectingMaterials",async control=>{try{const result=await source.session.inspectOccurrenceMaterial(selected.id,token,control);control.signal.throwIfAborted();const layer=result.scope==="occurrence"?result.layerUsage:undefined,material=layer?{id:layer.id,className:"IFCMATERIALLAYERSETUSAGE",name:layer.setName,attributes:[{name:"LAYERSETDIRECTION",value:layer.direction},{name:"DIRECTIONSENSE",value:layer.sense},{name:"OFFSETFROMLINE",value:layer.offset,unit:layer.unit,precision:layer.offsetPrecision},...(layer.extent===undefined?[]:[{name:"REFERENCEEXTENT",value:layer.extent,unit:layer.unit,precision:layer.extentPrecision}])],children:[{id:layer.set,className:"IFCMATERIALLAYERSET",name:layer.setName,attributes:[],children:layer.layers.map(item=>({id:item.id,className:"IFCMATERIALLAYER",name:item.layerName??item.name,attributes:[{name:"LAYERTHICKNESS",value:item.thickness,unit:layer.unit,precision:item.precision}],children:[{id:item.material,className:"IFCMATERIAL",name:item.name,attributes:[],children:[]}]}))}]}:{id:result.material,className:"IFCMATERIAL",name:result.value,attributes:[],children:[]};if(result.scope==="occurrence")materials.publish(key,{assignments:[{scope:"occurrence",relationId:result.relation,material}],diagnostics:[],directReadOnly:{affected:result.affected},...(result.replacementChoices?{reassignable:{relation:result.relation,expectedMaterial:result.material,revision:result.revision},existingOnlyReplacement:true,materialChoices:result.replacementChoices,materialChoicesTruncated:result.replacementChoicesTruncated}:{})});else materials.publish(key,{assignments:[{scope:"type",relationId:result.relation,typeId:result.type,typeRelationId:result.typeRelation,material}],diagnostics:[],sharedReadOnly:!result.editable,inherited:{type:result.type,typeRelation:result.typeRelation}})}catch(error){if(control.signal.aborted)throw error;if(!(error instanceof Error)||!error.message.startsWith("ifc.layer-usage.")&&!error.message.startsWith("ifc.occurrence-material.")&&!error.message.startsWith("ifc.inherited-material.")&&!error.message.startsWith("ifc.type-material."))throw error;materials.publish(key,error.message.startsWith("ifc.occurrence-material.")?{assignments:[],diagnostics:[],occurrenceUnavailable:true}:{assignments:[],diagnostics:[locale==="de"?"Das geerbte Material ist mehrdeutig oder für diese Ansicht nicht verfügbar.":"The inherited material is ambiguous or unavailable for this view."]})}});return;
  }
  if(current&&source?.edition==="IFC4"&&selected?.materialType&&!materialButton.disabled){
    const form=element<HTMLFormElement>("material-create-form");if(!element("material-view").hidden&&dirtySelectionForms.has(form)){element<HTMLInputElement>("material-create-name").focus();setStatus("materialDraft");return;}if(materials.close())return;
    const key={model:current,selected:String(selected.id),revision:editIdentity,selectionIsType:true},token=crypto.randomUUID();
    void operate("inspectingMaterials",async control=>{try{const result=await source.session.inspectTypeMaterialDisplay(selected.id,token,control);control.signal.throwIfAborted();materials.publish(key,{assignments:[{scope:"type",relationId:result.relation,material:{id:result.material,className:"IFCMATERIAL",name:result.value,attributes:[],children:[]}}],diagnostics:[],sharedReadOnly:!result.editable,...(result.editable?{renameable:{revision:result.revision,relation:result.relation,material:result.material,value:result.value,occurrences:result.occurrences}}:{})})}catch(error){if(control.signal.aborted)throw error;if(!(error instanceof Error)||!error.message.startsWith("ifc.type-material."))throw error;try{const result=await source.session.inspectTypeLayer(selected.id,token,control);control.signal.throwIfAborted();const set=result.set,material={id:set.id,className:"IFCMATERIALLAYERSET",name:set.setName,attributes:[],children:set.layers.map(item=>({id:item.id,className:"IFCMATERIALLAYER",name:item.layerName??item.name,attributes:[{name:"LAYERTHICKNESS",value:item.thickness,unit:set.unit,precision:item.precision}],children:[{id:item.material,className:"IFCMATERIAL",name:item.name,attributes:[],children:[]}]}))};materials.publish(key,{assignments:[{scope:"type",relationId:result.relation,typeId:result.type,material}],diagnostics:[],typeLayerReadOnly:{occurrences:result.occurrences}})}catch(layerError){if(control.signal.aborted)throw layerError;if(!(layerError instanceof Error)||!layerError.message.startsWith("ifc.type-layer.")&&!layerError.message.startsWith("ifc.layer-usage."))throw layerError;materials.publish(key,{assignments:[],diagnostics:[locale==="de"?"Das Typmaterial ist gemeinsam verwendet oder für diese Bearbeitung nicht verfügbar.":"The type material is shared or unavailable for this edit."]})}}});return;
  }
  if(current&&source?.edition==="IFC2X3"&&selected&&!materialButton.disabled){
    const form=element<HTMLFormElement>("material-create-form");if(!element("material-view").hidden&&dirtySelectionForms.has(form)){const choice=element<HTMLSelectElement>("material-create-existing");if(choice.getClientRects().length)choice.focus();else element<HTMLInputElement>("material-create-name").focus();setStatus("materialDraft");return;}if(materials.close())return;
    const key={model:current,selected:String(selected.id),revision:editIdentity,selectionIsType:false},token=crypto.randomUUID();
    void operate("inspectingMaterials",async control=>{try{const result=await source.session.inspectPrivateMaterial(selected.id,token,control);control.signal.throwIfAborted();materials.publish(key,{assignments:[{scope:"occurrence",relationId:result.relation,material:{id:result.material,className:"IFCMATERIAL",name:result.value,attributes:[],children:[]}}],diagnostics:[],...(result.renameEligible?{renameable:{revision:result.revision,relation:result.relation,material:result.material,value:result.value}}:{}),...(result.replacementChoices?{reassignable:{relation:result.relation,expectedMaterial:result.material,revision:result.revision},existingOnlyReplacement:true,materialChoices:result.replacementChoices,materialChoicesTruncated:result.replacementChoicesTruncated}:{})})}catch(error){if(control.signal.aborted)throw error;if(!(error instanceof Error)||!error.message.startsWith("ifc.material."))throw error;try{const result=await source.session.inspectLayer2(selected.id,token,control);control.signal.throwIfAborted();const layer=result.usage,material={id:layer.id,className:"IFCMATERIALLAYERSETUSAGE",name:layer.setName,attributes:[{name:"LAYERSETDIRECTION",value:layer.direction},{name:"DIRECTIONSENSE",value:layer.sense},{name:"OFFSETFROMLINE",value:layer.offset,unit:layer.unit}],children:[{id:layer.set,className:"IFCMATERIALLAYERSET",name:layer.setName,attributes:[],children:layer.layers.map(item=>({id:item.id,className:"IFCMATERIALLAYER",name:item.name,attributes:[{name:"LAYERTHICKNESS",value:item.thickness,unit:layer.unit}],children:[{id:item.material,className:"IFCMATERIAL",name:item.name,attributes:[],children:[]}]}))}]};materials.publish(key,{assignments:[{scope:"occurrence",relationId:result.relation,material}],diagnostics:[],directReadOnly:{affected:result.affected}})}catch(layerError){if(control.signal.aborted)throw layerError;if(!(layerError instanceof Error)||!layerError.message.startsWith("ifc.layer2."))throw layerError;materials.publish(key,{assignments:[],diagnostics:[locale==="de"?"Das Material ist gemeinsam verwendet oder für diese Bearbeitung nicht verfügbar.":"The material is shared or unavailable for this edit."]})}}});return;
  }
  if (!current || source?.edition !== "IFC4X3_ADD2" || !selected || materialButton.disabled || materials.close()) return;
  const key = { model: current, selected: String(selected.id), revision: source.history?.revision ?? 0,
    selectionIsType: ifcIsSubtype(selected.typeName, "IFCTYPEOBJECT") };
  void operate("inspectingMaterials", async control => {
    const snapshot = source.history ? await source.history.readSnapshot(editControl(control)) : source.snapshot;
    const inspection = await inspectMaterials(snapshot, selected.id, control);
    control.signal.throwIfAborted();
    materials.publish(key, inspection);
  });
};

function editMaterial(change: MaterialEdit): void {
  const current = model;
  const source = current?.source;
  const selected = current?.entities.get(entity.value);
  if(change.kind==="rename"&&current&&source?.edition==="IFC4"&&selected?.materialType&&!materialButton.disabled){const form=element<HTMLFormElement>("material-create-form"),submitted=captureSubmittedForm(current,form),command={kind:"setPrivateTypeMaterial" as const,type:selected.id,relation:change.relation,material:change.material,value:change.value};void operate("applying",async control=>{const result=await source.session.editPrivateTypeMaterialAtRevision(change.revision,command,control);if(!("kind" in result)||result.kind!=="type-material")throw Error("ifc.type-material.stale");if(submitted.fresh()){submitted.consumeEquivalent();materials.acceptedRename(change.relation,change.material,change.value)}if(!result.unchanged)showEditionEdit(current,result,command)});return;}
  if(change.kind==="rename"){if(!current||source?.edition!=="IFC2X3"||!selected||materialButton.disabled)return;const form=element<HTMLFormElement>("material-create-form"),submitted=captureSubmittedForm(current,form),command={kind:"setPrivateMaterial" as const,product:selected.id,relation:change.relation,material:change.material,value:change.value};void operate("applying",async control=>{const result=await source.session.editPrivateMaterialAtRevision(change.revision,command,control);if(!("kind" in result)||result.kind!=="material-name")throw Error("ifc.material.stale");if(submitted.fresh()){submitted.consumeEquivalent();materials.acceptedRename(change.relation,change.material,change.value)}if(!result.unchanged)showEditionEdit(current,result,command)});return;}
  if(change.kind==="replace"&&current&&(source?.edition==="IFC4"||source?.edition==="IFC2X3")&&selected&&!materialButton.disabled&&change.material.kind==="existing"&&change.replacement.revision){const form=element<HTMLFormElement>("material-create-form"),submitted=captureSubmittedForm(current,form),command={kind:"replaceOccurrenceMaterial" as const,product:selected.id,relation:change.replacement.relation,original:change.replacement.expectedMaterial,replacement:change.material.id};void operate("applying",async control=>{const result=await source.session.replaceOccurrenceMaterialAtRevision(change.replacement.revision!,command,control);if(!("kind" in result)||result.kind!=="material-replacement")throw Error("ifc.material-replace.stale");if(submitted.fresh()){submitted.consumeEquivalent();materials.acceptedReplacement(command.relation,command.replacement)}showEditionEdit(current,result,command)});return;}
  if (!current || source?.edition !== "IFC4X3_ADD2" || !selected || materialButton.disabled) return;
  void operate("applying", async control => {
    const options = editControl(control);
    const snapshot = source.history ? await source.history.readSnapshot(options) : source.snapshot;
    const assignment = { product: selected.id };
    let diff: IfcDiff;
    switch (change.kind) {
      case "assign":
        diff = await createMaterialAssignmentDiff(snapshot, { ...assignment, guid: newIfcGlobalId(), material: change.material }, control);
        break;
      case "replace":
        diff = await reassignMaterialDiff(snapshot, { ...assignment, ...change.replacement, material: change.material }, control);
        break;
      case "remove":
        diff = await removeMaterialAssignmentDiff(snapshot, { ...assignment, ...change.replacement }, control);
        break;
    }
    const history = source.history ?? await IfcEditHistory.create(snapshot, "persistedLocal", options);
    const staged = stageEdit(current, control, history);
    let inspection: IfcMaterialInspection | undefined;
    const edit = await history.executeAsync({ mutation: "applyDiff", diff }, history.revision, options, async (event, readSnapshot) => {
      let retained: Promise<IfcSnapshot> | undefined;
      const read = () => retained ??= readSnapshot();
      await staged.inspect(event, read);
      inspection = await inspectMaterials(await read(), selected.id, control);
    });
    staged.publish();
    showEdit(current, history, edit);
    if (inspection) materials.publish({ model: current, selected: String(selected.id), revision: history.revision, selectionIsType: false }, inspection);
  });
}

inspectProperties.onclick = () => {
  const current = model;
  const source = current?.source;
  const id = entity.value;
  const selected = current?.entities.get(id);
  if (!current || source?.edition !== "IFC4X3_ADD2" || !selected) return;
  void operate("inspectingProperties", async control => {
    const snapshot = source.history ? await source.history.readSnapshot(editControl(control)) : source.snapshot;
    const properties = await inspectScalarProperties(snapshot, selected.id, control);
    control.signal.throwIfAborted();
    current.propertiesByProduct.set(id, properties);
    propertyPage = 0;
    showProperties();
  });
};

function guardNumericPropertyPaste(event: ClipboardEvent, field: HTMLInputElement, integer: boolean): void {
  if (!locale || field.readOnly || field.disabled || !event.clipboardData) return;
  const pasted = event.clipboardData.getData("text/plain");
  const start = field.selectionStart ?? 0;
  const end = field.selectionEnd ?? start;
  const width = field.value.length - (end - start) + pasted.length;
  const code = width > numericPropertyInputLimit ? "property.numeric-length" :
    /[\r\n]/u.test(pasted) ? (integer ? "property.integer" : "property.real") : undefined;
  if (!code) return;
  event.preventDefault();
  setStatus("error", propertyInputErrors.get(code)?.[locale]);
}

propertyNumber.addEventListener("input", () => {
  if (model?.source.edition === "IFC4X3_ADD2") propertyNumberLocale = locale;
});
propertyCreateValue.addEventListener("input", () => { propertyCreateValueLocale = locale; });
propertyCreateForm.addEventListener("reset", () => { propertyCreateValueLocale = undefined; });

propertyNumber.onpaste = event => guardNumericPropertyPaste(event, propertyNumber, selectedProperty()?.kind === "integer" || selectedProperty()?.kind === "unset" && propertySetType.value === "IFCINTEGER");
propertyCreateValue.onpaste = event => {
  const type = propertyCreateType.value;
  if (type === "IFCINTEGER" || type === "IFCREAL") guardNumericPropertyPaste(event, propertyCreateValue, type === "IFCINTEGER");
};

propertySetType.onchange = () => {
  propertyNumberLocale = undefined;
  propertyValue.value = "";
  propertyNumber.value = "";
  propertyBoolean.value = propertySetType.value === "IFCLOGICAL" ? "U" : "T";
  updateControls();
};
async function transitionUnsetProperty(current: Model, property: ScalarProperty, value: IfcValue, control: OperationControl) {
  const source = current.source;
  if (source.edition !== "IFC4X3_ADD2") throw Error("property.owner");
  const options = editControl(control);
  const history = source.history ?? await IfcEditHistory.create(source.snapshot, "persistedLocal", options);
  const revision = history.revision, selected = entity.value;
  const snapshot = await history.readSnapshot(options);
  const rows = await inspectScalarProperties(snapshot, BigInt(selected), control);
  const row = rows.find(candidate => candidate.id === property.id);
  if (model !== current || current.source !== source || entity.value !== selected || selectedProperty() !== property || history.revision !== revision ||
      !row || row.shared || row.typeOwner !== undefined || row.unit !== undefined || row.quantity || row.index !== property.index ||
      row.setId !== property.setId || row.kind !== property.kind || row.type !== property.type || row.value !== property.value)
    throw Error("property.owner");
  if (value.kind === "unset" ? row.kind === "unset" : row.kind !== "unset") throw Error("property.state");
  control.signal.throwIfAborted();
  const edit = await history.executeAsync({ mutation: "setEntityValue", id: row.id, index: row.index, path: [], value }, revision, options);
  showEdit(current, history, edit);
}
propertyUnset.onclick = () => {
  const current = model, property = selectedProperty();
  if (!current || !property || property.kind === "unset" || property.unit !== undefined || property.shared || property.quantity) return;
  void operate("applying", control => transitionUnsetProperty(current, property, {kind:"unset"}, control));
};
propertyForm.onsubmit = event => {
  event.preventDefault();
  const current = model;
  const source = current?.source;
  const property = selectedProperty();
  if (!current || source?.edition !== "IFC4X3_ADD2" || !property || property.shared || property.formula !== undefined || !locale) return;
  const submit = (task: (control: OperationControl) => Promise<void>) => {
    const active = document.activeElement, origin = active instanceof HTMLElement && propertyForm.contains(active) ? active : undefined;
    const selected = committedEntity, row = property.id;
    let moved = false, approvedSource: Model["source"] = source;
    const noteInteraction = (event: Event) => { if (event.isTrusted && event.target !== origin) moved = true; };
    if (origin) for (const type of ["pointerdown", "keydown", "focusin"]) document.addEventListener(type, noteInteraction, true);
    void operate("applying", async control => { await task(control); approvedSource = current.source; }).finally(() => {
      if (!origin) return;
      for (const type of ["pointerdown", "keydown", "focusin"]) document.removeEventListener(type, noteInteraction, true);
      if (moved || model !== current || current.source !== approvedSource || committedEntity !== selected || selectedProperty()?.id !== row || operation || document.activeElement !== document.body || propertyForm.hidden || !origin.isConnected || (origin instanceof HTMLInputElement || origin instanceof HTMLButtonElement || origin instanceof HTMLSelectElement || origin instanceof HTMLTextAreaElement) && origin.disabled) return;
      origin.focus({preventScroll:true});
    });
  };
  if (property.kind === "unset") {
    const type = propertySetType.value, kind = unsetKinds[type], language = propertyNumberLocale ?? locale;
    if (!kind || property.unit !== undefined) return;
    const input = kind === "text" ? propertyValue.value : kind === "boolean" ? propertyBoolean.value : propertyNumber.value;
    submit(async control => {
      const scalar = editPropertyScalar({kind, type}, input, language);
      await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog, {kind:"named",name:type}, scalar), control, "validate-property-value");
      await transitionUnsetProperty(current, property, {kind:"typedValue",value:{name:type,items:[scalar]}}, control);
    });
    return;
  }
  if (property.kind === "text" && !propertyDraftChanged(property)) {
    modelStatus();
    return;
  }
  const input = property.kind === "text" ? propertyValue.value : property.kind === "boolean" ? propertyBoolean.value : propertyNumber.value;
  const language = propertyNumberLocale ?? locale;
  const selected = committedEntity;
  submit(async control => {
    let newerInput = false;
    const noteInput = () => { newerInput = true; };
    propertyNumber.addEventListener("input", noteInput);
    try {
      const scalar = editPropertyScalar(property, input, language);
      await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog, { kind: "named", name: property.type }, scalar), control, "validate-property-value");
      const value: IfcValue = property.quantity ? scalar : { kind: "typedValue", value: { name: property.type, items: [scalar] } };
      const options = editControl(control);
      const history = source.history ?? await IfcEditHistory.create(source.snapshot, "persistedLocal", options);
      const revision = history.revision;
      const edit = await history.executeAsync({ mutation: "setEntityValue", id: property.id, index: property.index, path: [], value }, revision, options);
      if (edit) showEdit(current, history, edit);
      else updateControls();
      if (!edit && !control.signal.aborted && (property.kind === "integer" || property.kind === "real") && !newerInput && model === current && current.source === source && committedEntity === selected && selectedProperty() === property && history.revision === revision && propertyNumber.value === input && (propertyNumberLocale ?? locale) === language) {
        propertyNumber.value = property.value;
        propertyNumberLocale = undefined;
        reconcileUnloadProtection();
      }
    } finally {
      propertyNumber.removeEventListener("input", noteInput);
    }
  });
};

propertyCreateType.onchange = () => {
  updateControls();
  if (propertyCreateType.value === "IFCLOGICAL") propertyCreateChoice.value = "U";
  else if (propertyCreateType.value === "IFCBOOLEAN" && propertyCreateChoice.value === "U") propertyCreateChoice.value = "T";
};
propertyCreateForm.onsubmit = event => {
  event.preventDefault();
  const current = model;
  const source = current?.source;
  const selected = current?.entities.get(entity.value);
  if (!current || source?.edition !== "IFC4X3_ADD2" || !selected || !locale || propertyCreate.hidden) return;
  const language = propertyCreateValueLocale ?? locale;
  const type = propertyCreateType.value;
  const raw = type === "IFCBOOLEAN" || type === "IFCLOGICAL" ? propertyCreateChoice.value :
    type === "IFCTEXT" ? propertyCreateText.value : propertyCreateValue.value;
  const setName = propertyCreateSet.value.trim();
  const propertyName = propertyCreateName.value.trim();
  const submitted = captureSubmittedForm(current, propertyCreateForm);
  const active = document.activeElement, origin = active instanceof HTMLElement && propertyCreateForm.contains(active) ? active : undefined;
  const selectedId = committedEntity;
  let moved = false, approvedSource: Model["source"] = source;
  const noteInteraction = (event: Event) => { if (event.isTrusted && event.target !== origin) moved = true; };
  if (origin) for (const type of ["pointerdown", "keydown", "focusin"]) document.addEventListener(type, noteInteraction, true);
  void operate("applying", async control => {
    const options = editControl(control);
    const snapshot = source.history ? await source.history.readSnapshot(options) : source.snapshot;
    const value = authoredPropertyValue(type, raw, language);
    const diff = await runIfcIoSteps(createIfc4x3PropertyDiffSteps(snapshot, {
      objectId: selected.id, setName, propertyName, value, guids: { set: newIfcGlobalId(), relation: newIfcGlobalId() },
    }), control, "property-authoring");
    const property = diff.entities?.added?.find(change => change.entity.name === "IFCPROPERTYSINGLEVALUE")?.entity.id;
    const history = source.history ?? await IfcEditHistory.create(snapshot, "persistedLocal", options);
    const staged = stageEdit(current, control, history, { property });
    const edit = await history.executeAsync({ mutation: "applyDiff", diff }, history.revision, options, async (event, snapshot) => { await staged.inspect(event, snapshot); control.signal.throwIfAborted(); if (!submitted.fresh()) throw new Error("property.stale"); });
    staged.publish();
    showEdit(current, history, edit);
    approvedSource = current.source;
    if (edit && submitted.fresh()) {
      submitted.consume(edit);
      propertyCreateName.value = "";
      propertyCreateValue.value = "";
      propertyCreateValueLocale = undefined;
      propertyCreateText.value = "";
    }
  }).finally(() => {
    if (!origin) return;
    for (const type of ["pointerdown", "keydown", "focusin"]) document.removeEventListener(type, noteInteraction, true);
    if (moved || model !== current || current.source !== approvedSource || committedEntity !== selectedId || operation || document.activeElement !== document.body || !origin.isConnected || (origin instanceof HTMLInputElement || origin instanceof HTMLButtonElement || origin instanceof HTMLSelectElement || origin instanceof HTMLTextAreaElement) && origin.disabled) return;
    origin.focus({preventScroll:true});
  });
};

inspectGeometry.onclick = () => {
  const current = model;
  const source = current?.source;
  const id = entity.value;
  const mesh = current?.productMeshes.get(id);
  if (!current || source?.edition !== "IFC4X3_ADD2" || !current.productMeshes.has(id)) return;
  const product = BigInt(id);
  const retainedHistory = source.history, capturedSnapshot = source.snapshot, revision = retainedHistory?.revision;
  const priorDisk=current.diskByProduct.get(id),diskVersion=formDraftVersions.get(diskForm)??0,diskBefore=[diskRadius.value,diskRadius.validity.badInput] as const;
  const priorStation=current.stationByProduct.get(id),stationVersion=formDraftVersions.get(stationForm)??0,stationBefore=[stationStart.value,stationEnd.value,stationStart.validity.badInput,stationEnd.validity.badInput] as const;
  const initiallyFocused = document.activeElement === inspectGeometry || document.activeElement === document.body;
  let interrupted = false, completed = false;
  const reveal = { signal: undefined as AbortSignal | undefined };
  const interrupt = () => { interrupted = true; };
  for (const event of ["focusin", "pointerdown", "keydown", "wheel", "touchstart"]) {
    document.addEventListener(event, interrupt, true);
  }
  void operate("inspecting", async control => {
    reveal.signal = control.signal;
    const snapshot = source.history ? await source.history.readSnapshot(editControl(control)) : source.snapshot;
    let extrusion = mesh && await inspectExtrusionDepth(snapshot, product, mesh.entityId, control);
    if(extrusion && current.entities.get(id)?.typeName === "IFCSLAB"){try{extrusion=await inspectIfc4x3SlabDimensions(snapshot,product,control);}catch(failure){if(control.signal.aborted || !(failure instanceof Error) || !(failure.message.startsWith("duplicate.") || failure.message.startsWith("geometry.") || failure.message === "slab.dimensions-unavailable"))throw failure;extrusion=undefined;}}
    if(extrusion && current.entities.get(id)?.typeName === "IFCWALL"){try{extrusion=await inspectIfc4x3WallDimensions(snapshot,product,control);}catch(failure){if(control.signal.aborted || !(failure instanceof Error) || !(failure.message.startsWith("duplicate.") || failure.message.startsWith("geometry.") || failure.message.startsWith("exchange.") || failure.message === "slab.dimensions-unavailable" || failure.message === "wall.dimensions-unavailable"))throw failure;}}
    const disk=mesh?await inspectDiskRadius(snapshot,product,mesh.entityId,control):undefined;
    const station=mesh?await inspectSectionStationEdit(snapshot,product,mesh.entityId,control):undefined;
    const placement = await inspectLocalPlacement(snapshot, product, control);
    control.signal.throwIfAborted();
    if(model!==current||current.source!==source||source.history!==retainedHistory||source.snapshot!==capturedSnapshot||retainedHistory?.revision!==revision||entity.value!==id)return;
    const preserveDisk=!!priorDisk&&!diskForm.hidden&&(numericGeometryDraftChanged(diskRadius,priorDisk.radius)||(formDraftVersions.get(diskForm)??0)!==diskVersion||diskBefore[0]!==diskRadius.value||diskBefore[1]!==diskRadius.validity.badInput);
    if(preserveDisk&&(!disk||disk.item!==priorDisk.item||disk.directrix!==priorDisk.directrix||disk.index!==priorDisk.index||disk.radius!==priorDisk.radius||disk.inner!==priorDisk.inner))return;
    if(priorDisk&&current.diskByItem.get(priorDisk.item)===priorDisk)current.diskByItem.delete(priorDisk.item);current.diskByProduct.set(id,disk??null);if(disk)current.diskByItem.set(disk.item,disk);if(!preserveDisk)diskRadius.value=disk?String(disk.radius):"";
    const preserveStation=!!priorStation&&!stationForm.hidden&&(numericGeometryDraftChanged(stationStart,priorStation.stations[0].value)||numericGeometryDraftChanged(stationEnd,priorStation.stations[1].value)||(formDraftVersions.get(stationForm)??0)!==stationVersion||stationBefore[0]!==stationStart.value||stationBefore[1]!==stationEnd.value||stationBefore[2]!==stationStart.validity.badInput||stationBefore[3]!==stationEnd.validity.badInput);
    if(preserveStation&&(!station||station.item!==priorStation.item||station.directrix!==priorStation.directrix||station.length!==priorStation.length||station.curvature!==priorStation.curvature||station.stations.some((slot,i)=>slot.id!==priorStation.stations[i]!.id||slot.index!==priorStation.stations[i]!.index||slot.value!==priorStation.stations[i]!.value)))return;
    if(priorStation)for(const slot of priorStation.stations)if(current.stationByPoint.get(slot.id)===priorStation)current.stationByPoint.delete(slot.id);
    current.stationByProduct.set(id,station??null);if(station)for(const slot of station.stations)current.stationByPoint.set(slot.id,station);
    if(!preserveStation){stationStart.value=station?String(station.stations[0].value):"";stationEnd.value=station?String(station.stations[1].value):"";}
    current.extrusionByProduct.set(id, extrusion ?? null);
    if (extrusion) {
      current.extrusionByItem.set(extrusion.item, extrusion);
      if (extrusion.section) current.extrusionByItem.set(extrusion.section.profile, extrusion);
      if (extrusion.roundColumn) current.extrusionByItem.set(extrusion.roundColumn.profile, extrusion);
    }
    current.placementByProduct.set(id, placement ?? null);
    if (placement && !placement.copy) current.placementByPoint.set(placement.point, placement);
    extrusionDepth.value = extrusion ? String(extrusion.value) : "";
    reflectBeamSection(extrusion?.section);
    roundRadius.value = extrusion?.roundColumn ? String(extrusion.roundColumn.radius.value) : "";
    reflectPlacement(placement);
    completed = !!extrusion;
  }).finally(() => {
    for (const event of ["focusin", "pointerdown", "keydown", "wheel", "touchstart"]) {
      document.removeEventListener(event, interrupt, true);
    }
    if(!completed&&initiallyFocused&&!interrupted&&reveal.signal&&!reveal.signal.aborted&&model===current&&current.source===source&&source.history===retainedHistory&&source.snapshot===capturedSnapshot&&retainedHistory?.revision===revision&&entity.value===id&&committedEntity===id&&current.diskByProduct.get(id)&&!diskForm.hidden&&!diskRadius.disabled){diskRadius.scrollIntoView({block:"nearest",inline:"nearest",behavior:"auto"});diskRadius.focus({preventScroll:true});return;}
    if(!completed&&initiallyFocused&&!interrupted&&reveal.signal&&!reveal.signal.aborted&&model===current&&current.source===source&&source.history===retainedHistory&&source.snapshot===capturedSnapshot&&retainedHistory?.revision===revision&&entity.value===id&&committedEntity===id&&current.stationByProduct.get(id)&&!stationForm.hidden&&!stationStart.disabled){stationStart.scrollIntoView({block:"nearest",inline:"nearest",behavior:"auto"});stationStart.focus({preventScroll:true});return;}
    if (!completed || !initiallyFocused || interrupted || !reveal.signal || reveal.signal.aborted ||
        model !== current || current.source !== source || source.history !== retainedHistory ||
        source.snapshot !== capturedSnapshot || retainedHistory?.revision !== revision ||
        entity.value !== id || extrusionDepth.disabled || extrusionForm.hidden) return;
    const pane = extrusionDepth.closest<HTMLElement>(".inspector");
    if (!pane) return;
    if (pane.scrollHeight > pane.clientHeight + 1) {
      const box = pane.getBoundingClientRect();
      const top = Math.max(0, box.top), bottom = Math.min(innerHeight, box.bottom);
      const form = extrusionForm.getBoundingClientRect();
      const target = form.height <= bottom - top ? form : extrusionDepth.getBoundingClientRect();
      const margin = Math.min(8, Math.max(0, (bottom - top - target.height) / 2));
      if (target.bottom > bottom) pane.scrollTop += target.bottom - bottom + margin;
      else if (target.top < top) pane.scrollTop += target.top - top - margin;
      extrusionDepth.focus({ preventScroll: true });
    } else {
      const target = extrusionForm.getBoundingClientRect().height <= innerHeight ? extrusionForm : extrusionDepth;
      target.scrollIntoView({ block: "nearest", inline: "nearest", behavior: "auto" });
    }
  });
};

const propertyEntities = new Set(["IFCPROPERTYSINGLEVALUE", "IFCPROPERTYSET", "IFCRELDEFINESBYPROPERTIES"]);

function stageEdit(current: Model, control: OperationControl, history:IfcEditHistory, focus: { product?: string; property?: bigint; openingRelation?: bigint; openingTextOwner?: string; sectionStation?: { product: bigint; item: bigint }; diskRadius?: { product: bigint; item: bigint }; columnSection?: { product: bigint; item?: bigint; kind: "beam" | "column" | "slab" | "wall" | "round-column" } } = {}) {
  const diskStageVersion=formDraftVersions.get(diskForm)??0;
  const stationStageVersion=formDraftVersions.get(stationForm)??0;
  let staged: {
    preview?: { view: Preview; products: Model["productMeshes"] };
    visibility?: ModelVisibility;
    structure?: Pick<Model, "entities" | "entityOrder" | "entitiesByGlobalId" | "hasTextureMaps" | "hasGrid" | "prismStoreys" | "spatial" | "openingHosts" | "slabOpenings">;
    preferred?: string;
    inspectedPlacement?: LocalPlacement | null;
    inspectedProperties?: ScalarProperty[];
    inspectedDisks?: {previous:IfcDiskRadiusEdit;next:IfcDiskRadiusEdit}[];
    retainedDisk?: {proof:IfcDiskRadiusEdit;keepDraft:boolean};
    inspectedStations?: {previous:IfcSectionStationEdit;next:IfcSectionStationEdit}[];
    retainedStation?: {proof:IfcSectionStationEdit;keepDraft:boolean};
    propertyOnly: boolean;
  } | undefined;
  const inspect = async (event: IfcEditEvent, snapshot: () => Promise<IfcSnapshot>) => {
    const affected: ExtrusionDepth[] = [];
    const moved: LocalPlacement[] = [];
    const affectedDisks=new Set<IfcDiskRadiusEdit>();
    const affectedStations=new Set<IfcSectionStationEdit>(),possiblePointStations=new Set<bigint>(),possibleFixedStations=new Set<bigint>();
    let geometryChange = false;
    let storeyChanged = false;
    for (const change of event.diff.entities?.modified ?? []) {
      const target = current.extrusionByItem.get(change.id);
      const placement = current.placementByPoint.get(change.id);
      const disk=current.diskByItem.get(change.id);if(disk&&change.diff.args?.modified?.some(({index})=>index===disk.index))affectedDisks.add(disk);
      const station=current.stationByPoint.get(change.id);
      if(station&&change.diff.args?.modified?.some(({index})=>station.stations.some(slot=>slot.id===change.id&&slot.index===index)))affectedStations.add(station);
      if(!station)for(const {index,value} of change.diff.args?.modified??[]){
        if(value.kind!=="typedValue"||value.value.name!=="IFCLENGTHMEASURE")continue;
        if(index===0)possiblePointStations.add(change.id);
        if(index===3||index===4)possibleFixedStations.add(change.id);
      }
      const argumentsChanged = change.diff.args?.modified;
      if (target && argumentsChanged?.some(({ index }) => change.id === target.item ? index === target.index :
        index === target.section?.width.index || index === target.section?.height.index || index === target.roundColumn?.radius.index)) affected.push(target);
      if (placement && argumentsChanged?.some(item => item.index === placement.index)) moved.push(placement);
      const type = current.entities.get(String(change.id))?.typeName;
      storeyChanged ||= type === "IFCBUILDINGSTOREY";
      geometryChange ||= (!type || !ifcIsSubtype(type, "IFCPHYSICALSIMPLEQUANTITY")) &&
        argumentsChanged?.some(item => item.value.kind === "real" || placementCoordinates(item.value) !== undefined) === true;
    }
    const changedEntities = [...(event.diff.entities?.added ?? []), ...(event.inverse.entities?.added ?? [])];
    const structural = changedEntities.length > 0;
    const propertyOnly = structural && changedEntities.every(change => propertyEntities.has(change.entity.name)) &&
      (event.diff.entities?.modified ?? []).every(change => current.entities.get(String(change.id))?.typeName === "IFCPROPERTYSET");
    const materialOnly = structural && changedEntities.every(change => change.entity.name === "IFCMATERIAL" || change.entity.name === "IFCRELASSOCIATESMATERIAL") &&
      (event.diff.entities?.modified ?? []).every(change => current.entities.get(String(change.id))?.typeName === "IFCRELASSOCIATESMATERIAL");
    const metadataOnly = propertyOnly || materialOnly;
    let stationSnapshot:IfcSnapshot|undefined;
    if(possiblePointStations.size||possibleFixedStations.size){
      stationSnapshot=await snapshot();
      for(let i=0;i<stationSnapshot.entities.length;i++){
        if(i%1024===0)await ifcCheckpoint(control,"station-history",i,stationSnapshot.entities.length);
        const candidate=stationSnapshot.entities[i]!;
        if((candidate.name==="IFCPOINTBYDISTANCEEXPRESSION"&&possiblePointStations.has(candidate.id))||
           (candidate.name==="IFCFIXEDREFERENCESWEPTAREASOLID"&&possibleFixedStations.has(candidate.id)))geometryChange=true;
      }
    }
    const needsPreview = focus.diskRadius !== undefined || affectedDisks.size > 0 || focus.sectionStation !== undefined || affectedStations.size > 0 || focus.openingRelation !== undefined || affected.length > 0 || moved.length > 0 || geometryChange || (structural && !metadataOnly);
    if (!needsPreview && !structural && !storeyChanged) return;
    const source = stationSnapshot??await snapshot();
    const structure = structural || storeyChanged ? { ...await prepareEntities(source, control),
      prismStoreys: metadataOnly && !storeyChanged ? current.prismStoreys : await preparePrismStoreys(source, control),
      spatial: metadataOnly ? current.spatial : current.spatial && await inspectSpatialIndex(source, control),
    } : undefined;
    const voids = event.diff.entities?.added?.filter(row => row.entity.name === "IFCRELVOIDSELEMENT").map(row => row.entity) ?? [];
    const cutters = new Set(voids.flatMap(relation => relation.args[5]?.kind === "reference" ? [relation.args[5].value] : []));
    const openingWork = voids.length || focus.openingRelation !== undefined ? Math.max(current.openingWork ?? 0, 8_000_000) : current.openingWork;
    const textured = structure?.hasTextureMaps ?? current.hasTextureMaps;
    const textureSource=needsPreview?texturePreviewSource(current.original,control,history,undefined,new Set([
      ...(event.diff.entities?.modified??[]).map(row=>row.id),...changedEntities.map(row=>row.entity.id),
    ]),{event,snapshot:source}):undefined;
    const preview = needsPreview ? await preparePlacedPreview(source, textured, control, openingWork,textureSource) : undefined;
    if (focus.columnSection) {
      const { product, item, kind } = focus.columnSection;
      const mesh = preview?.products.get(String(product));
      if ((item !== undefined && mesh?.entityId !== item) || !(kind === "round-column" ? validRoundColumnPreview(mesh) : validRectangularExtrusionPreview(mesh))) throw Error(kind === "wall" ? "wall.section-unrepresentable" : kind === "slab" ? "slab.section-unrepresentable" : kind === "beam" ? "beam.section-unrepresentable" : "column.section-unrepresentable");
    }
    const inspectedDisks:{previous:IfcDiskRadiusEdit;next:IfcDiskRadiusEdit}[]=[];
    for(const previous of affectedDisks){const next=await inspectDiskRadius(source,previous.product,previous.item,control);if(!next||preview?.products.get(String(previous.product))?.entityId!==previous.item)throw Error("disk.radius-unavailable");inspectedDisks.push({previous,next});}
    if(focus.diskRadius&&preview?.products.get(String(focus.diskRadius.product))?.entityId!==focus.diskRadius.item)throw Error("disk.radius-unavailable");
    const inspectedStations:{previous:IfcSectionStationEdit;next:IfcSectionStationEdit}[]=[];
    for(const previous of affectedStations){
      const next=await inspectSectionStationEdit(source,previous.product,previous.item,control);
      if(!next||preview?.products.get(String(previous.product))?.entityId!==previous.item)throw Error("section.station-unavailable");
      inspectedStations.push({previous,next});
    }
    if(focus.sectionStation&&preview?.products.get(String(focus.sectionStation.product))?.entityId!==focus.sectionStation.item)throw Error("section.station-unavailable");
    const visibility = preview && await applyModelVisibility(preview.view, preview.products, structure?.entities ?? current.entities, current.visibility?.hidden, control);
    const products = preview?.products ?? current.productMeshes;
    if (affected.some(target => products.get(String(target.product))?.entityId !== target.item)) throw new Error("The edited extrusion could not be previewed");
    if ((focus.product && !products.has(focus.product)) || moved.some(target => !products.has(String(target.product)))) throw new Error("The edited placement could not be previewed");
    if (focus.openingRelation !== undefined && (!preview || preview.view.findings.some(finding =>
      finding.code.startsWith("geometry.opening-") && finding.entityIds.some(id => id === focus.openingRelation || String(id) === focus.product)))) {
      throw new Error(locale ? labels[locale].openingPreview : "The wall opening could not be previewed");
    }
    for (const relation of voids) {
      const host = relation.args[4];
      const refused = preview?.view.findings.some(finding =>
        finding.code.startsWith("geometry.opening-") && finding.entityIds.includes(relation.id));
      if (host?.kind !== "reference" || !products.has(String(host.value)) || refused) {
        throw new Error(locale ? labels[locale].openingPreview : "The wall opening could not be previewed");
      }
    }
    const newElement = event.diff.entities?.added?.find(row => !cutters.has(row.entity.id) && ifcIsSubtype(row.entity.name, "IFCELEMENT"))?.entity.id;
    if (newElement !== undefined && event.kind !== "undo" && !products.has(String(newElement))) throw new Error("The authored element could not be previewed");
    const preferredCandidate = newElement === undefined ? focus.product ?? entity.value : String(newElement);
    const preferred = structure?.entities.has(preferredCandidate) ? preferredCandidate : undefined;
    const inspectedPlacement = structure && !metadataOnly && preferred && current.placementByProduct.has(preferred)
      ? await inspectLocalPlacement(source, BigInt(preferred), control) ?? null : undefined;
    const inspectedProperties = propertyOnly && preferred && (focus.property !== undefined || current.propertiesByProduct.has(preferred))
      ? await inspectScalarProperties(source, BigInt(preferred), control) : undefined;
    const previousDisk=structure?current.diskByProduct.get(entity.value):undefined,diskDirty=!!previousDisk&&!diskForm.hidden&&numericGeometryDraftChanged(diskRadius,previousDisk.radius);
    let retainedDisk:{proof:IfcDiskRadiusEdit;keepDraft:boolean}|undefined;
    if(previousDisk&&preferred===entity.value&&committedEntity===entity.value){const proof=await inspectDiskRadius(source,previousDisk.product,previousDisk.item,control);if(proof&&products.get(preferred)?.entityId===proof.item&&proof.item===previousDisk.item&&proof.directrix===previousDisk.directrix&&proof.index===previousDisk.index&&proof.radius===previousDisk.radius&&proof.inner===previousDisk.inner)retainedDisk={proof,keepDraft:diskDirty};}
    if(diskDirty&&!retainedDisk)throw Error("disk.radius-unavailable");
    const previousStation=structure?current.stationByProduct.get(entity.value):undefined;
    const stationDirty=!!previousStation&&!stationForm.hidden&&(numericGeometryDraftChanged(stationStart,previousStation.stations[0].value)||numericGeometryDraftChanged(stationEnd,previousStation.stations[1].value));
    let retainedStation:{proof:IfcSectionStationEdit;keepDraft:boolean}|undefined;
    if(previousStation&&preferred===entity.value&&committedEntity===entity.value){
      const proof=await inspectSectionStationEdit(source,previousStation.product,previousStation.item,control);
      if(proof&&products.get(preferred)?.entityId===proof.item&&proof.directrix===previousStation.directrix&&proof.length===previousStation.length&&proof.stations.every((slot,i)=>slot.id===previousStation.stations[i]!.id&&slot.index===previousStation.stations[i]!.index&&slot.value===previousStation.stations[i]!.value))retainedStation={proof,keepDraft:stationDirty};
    }
    if(stationDirty&&!retainedStation)throw Error("section.station-unavailable");
    staged = { preview, visibility, structure, preferred, inspectedPlacement, inspectedProperties, inspectedDisks, retainedDisk, inspectedStations, retainedStation, propertyOnly };
  };
  const publish = () => {
    if (!staged) return;
    if (staged.preview) {
      current.placed = staged.preview.view;
      current.productMeshes = staged.preview.products;
      current.visibility = staged.visibility;
      closeIsolation(current);
      resetSection();
      resetMeasurement(!placedPreview(current)?.meshes.length);
    }
    if (staged.structure) {
      const oldEntity = current.entities.get(entity.value), nextEntity = staged.structure.entities.get(entity.value);
      const textKey = field.value as TextField, oldText = oldEntity?.fields.get(textKey), nextText = nextEntity?.fields.get(textKey);
      const preserveOpeningText = focus.openingTextOwner === entity.value && committedEntity === entity.value && staged.preferred === entity.value && name.value !== loadedTextField && oldEntity?.typeName === nextEntity?.typeName && oldText !== undefined && nextText !== undefined && oldText.index === nextText.index && oldText.value === nextText.value && oldText.editable === nextText.editable && oldText.optional === nextText.optional ? { key: textKey, value: name.value } : undefined;
      const samePropertyOwner = staged.propertyOnly && focus.property !== undefined && staged.preferred === entity.value && committedEntity === entity.value;
      const selected = samePropertyOwner ? selectedProperty() : undefined;
      const draft = selected && propertyDraftChanged(selected) ? { id: selected.id, value: propertyValue.value, number: propertyNumber.value, choice: propertyBoolean.value, type: propertySetType.value, locale: propertyNumberLocale } : undefined;
      current.entities = staged.structure.entities;
      current.entityOrder = staged.structure.entityOrder;
      current.entitiesByGlobalId = staged.structure.entitiesByGlobalId;
      current.hasTextureMaps = staged.structure.hasTextureMaps;
      current.hasGrid = staged.structure.hasGrid;
      current.openingHosts = staged.structure.openingHosts;
      current.slabOpenings = staged.structure.slabOpenings;
      if (current.prismStoreys !== staged.structure.prismStoreys) showPrismStoreys(staged.structure.prismStoreys);
      current.prismStoreys = staged.structure.prismStoreys;
      current.spatial = staged.structure.spatial;
      if (staged.preview) {
        current.diskByProduct.clear();current.diskByItem.clear();
        current.stationByProduct.clear();current.stationByPoint.clear();
        current.extrusionByProduct.clear();
        current.extrusionByItem.clear();
        current.placementByProduct.clear();
        current.placementByPoint.clear();
      }
      if(staged.retainedDisk){const proof=staged.retainedDisk.proof;current.diskByProduct.set(String(proof.product),proof);current.diskByItem.set(proof.item,proof);}
      if(staged.retainedStation){const proof=staged.retainedStation.proof;current.stationByProduct.set(String(proof.product),proof);for(const slot of proof.stations)current.stationByPoint.set(slot.id,proof);}
      if (staged.preferred && staged.inspectedPlacement !== undefined) {
        current.placementByProduct.set(staged.preferred, staged.inspectedPlacement);
        if (staged.inspectedPlacement && !staged.inspectedPlacement.copy) {
          current.placementByPoint.set(staged.inspectedPlacement.point, staged.inspectedPlacement);
        }
      }
      current.propertiesByProduct.clear();
      current.propertyById.clear();
      if (staged.preferred && staged.inspectedProperties) current.propertiesByProduct.set(staged.preferred, staged.inspectedProperties);
      searchGeneration++;
      searchPending = false;
      matched = search.value.trim() ? matched.filter(id => current.entities.has(id)) : current.entityOrder;
      entityPage = Math.min(entityPage, Math.max(0, Math.ceil(matched.length / entityPageSize) - 1));
      showEntityPage(staged.preferred);
      if (samePropertyOwner) {
        showProperties(String(draft?.id ?? focus.property));
        if (draft && selectedProperty()?.id === draft.id) {
          propertyValue.value = draft.value;
          propertyNumber.value = draft.number;
          propertyBoolean.value = draft.choice;
          propertySetType.value = draft.type;
          propertyNumberLocale = draft.locale;
          updateControls();
        }
      } else {
        readEntity(!preserveOpeningText, focus.property === undefined ? undefined : String(focus.property),staged.retainedStation?.keepDraft===true,staged.retainedDisk?.keepDraft===true);
        if (preserveOpeningText && committedEntity === focus.openingTextOwner && committedField === preserveOpeningText.key) {
          name.value = preserveOpeningText.value;
          refreshUnloadProtection();
          updateControls();
        }
      }
      showSpatialRows();
    }
    for(const {previous,next} of staged.inspectedDisks??[]){current.diskByProduct.set(String(next.product),next);current.diskByItem.set(next.item,next);if(entity.value===String(next.product)&&(formDraftVersions.get(diskForm)??0)===diskStageVersion&&!numericGeometryDraftChanged(diskRadius,previous.radius))diskRadius.value=String(next.radius);}
    for(const {previous,next} of staged.inspectedStations??[]){
      current.stationByProduct.set(String(next.product),next);for(const slot of next.stations)current.stationByPoint.set(slot.id,next);
      if(entity.value===String(next.product)&&(formDraftVersions.get(stationForm)??0)===stationStageVersion){
        if(!numericGeometryDraftChanged(stationStart,previous.stations[0].value))stationStart.value=String(next.stations[0].value);
        if(!numericGeometryDraftChanged(stationEnd,previous.stations[1].value))stationEnd.value=String(next.stations[1].value);
      }
    }
    if (staged.preview) scheduleSectionDraw();
  };
  return { inspect, publish };
}

async function preparePrismStoreys(snapshot: IfcSnapshot, control: OperationControl): Promise<readonly PrismStorey[] | undefined> {
  const storeys = await runIfcIoSteps(listIfc4x3PrismStoreysSteps(snapshot), control, "prism-storeys");
  return storeys.length || !snapshot.entities.length ? storeys : undefined;
}

function showPrismStoreys(storeys: readonly PrismStorey[] | undefined, previous = prismStorey.value): void {
  const prompt = new Option(locale ? labels[locale].prismChooseStorey : "", "");
  prompt.disabled = true;
  prismStorey.replaceChildren(prompt);
  for (const { id, name } of storeys ?? []) {
    prismStorey.add(new Option(name ? `${name} #${id}` : `#${id}`, String(id)));
  }
  prismStorey.value = storeys?.length === 1 ? String(storeys[0]!.id) : storeys?.some(storey => String(storey.id) === previous) ? previous : "";
}

prismStorey.onchange = updateControls;

function showPrism(): void {
  if (!locale) return;
  const text = labels[locale];
  const slab = activePrism === "slab", round = activePrism === "round-column", column = activePrism === "column" || round, beam = activePrism === "beam";
  wallThickness.disabled = round;
  wallThickness.closest("label")!.hidden = round;
  element("wall-length-label").textContent = round ? text.prismRadius : column ? text.columnWidth : text.wallLength;
  element("wall-x-label").textContent = beam ? text.beamX : text.wallX;
  element("wall-y-label").textContent = beam ? text.beamY : text.wallY;
  element("prism-beam-note").hidden = !beam;
  element("prism-beam-note").textContent = text.beamNote;
  element("wall-thickness-label").textContent = beam ? text.beamWidth : column ? text.columnDepth : slab ? text.slabWidth : text.wallThickness;
  element("wall-height-label").textContent = beam ? text.beamHeight : slab ? text.slabThickness : text.wallHeight;
  wallName.placeholder = beam ? text.beamDefault : column ? text.columnDefault : slab ? text.slabDefault : text.wallDefault;
  wallCreate.textContent = beam ? text.beamCreate : column ? text.columnCreate : slab ? text.slabCreate : text.wallCreate;
}

prismKind.onchange = () => {
  const next = prismKind.value;
  if (next !== "wall" && next !== "slab" && next !== "column" && next !== "beam" && next !== "round-column") return;
  const inputs = [wallLength, wallThickness, wallHeight];
  prismDrafts.set(activePrism, { name: wallName.value, dimensions: inputs.map(input => input.value) });
  activePrism = next;
  const draft = prismDrafts.get(next);
  wallName.value = draft?.name ?? "";
  const nextDimensions = draft?.dimensions ?? prismDefaults[next];
  for (const [index, input] of inputs.entries()) input.value = nextDimensions[index]!;
  showPrism();
};

wallForm.onsubmit = event => {
  event.preventDefault();
  const current = model;
  const source = current?.source;
  if (!current?.prismStoreys || source?.edition !== "IFC4X3_ADD2" || !locale) return;
  const storeyId = current.prismStoreys.find(storey => String(storey.id) === prismStorey.value)?.id;
  if (current.prismStoreys.length && storeyId === undefined) return;
  const text = labels[locale];
  const common = { name: wallName.value || wallName.placeholder, height: wallHeight.valueAsNumber, position: { x: wallX.valueAsNumber, y: wallY.valueAsNumber } };
  const input = activePrism === "round-column"
    ? { ...common, kind: "round-column" as const, radius: wallLength.valueAsNumber }
    : { ...common, kind: activePrism, length: wallLength.valueAsNumber, thickness: wallThickness.valueAsNumber };
  if (input.kind === "beam" || input.kind === "round-column") {
    const retainedHistory = source.history, capturedSnapshot = source.snapshot, revision = retainedHistory?.revision ?? 0, selectedStorey = prismStorey.value;
    if (!retainedHistory && !capturedSnapshot) return;
    const guid = newIfcGlobalId(), containmentGuid = newIfcGlobalId();
    const guids = { project: newIfcGlobalId(), site: newIfcGlobalId(), building: newIfcGlobalId(), storey: newIfcGlobalId(), wall: newIfcGlobalId(), projectSite: newIfcGlobalId(), siteBuilding: newIfcGlobalId(), buildingStorey: newIfcGlobalId(), containment: newIfcGlobalId() };
    const spatialNames = { project: text.projectDefault, site: text.siteDefault, building: text.buildingDefault, storey: text.storeyDefault };
    void operate("applying", async control => {
      const options = editControl(control);
      const history = retainedHistory ?? await IfcEditHistory.create(capturedSnapshot!, "persistedLocal", options);
      const original = await history.readSnapshot(options);
      const diff = original.entities.length
        ? await runIfcIoSteps(insertIfc4x3WallSteps(original, { ...input, ...(storeyId === undefined ? {} : { storeyId }), guid, containmentGuid }), control, "beam-authoring")
        : createIfc4x3WallDiff(original, { ...input, firstId: 1n, guids, spatialNames });
      const check = () => {
        control.signal.throwIfAborted();
        if (model !== current || current.source !== source || source.history !== retainedHistory || source.snapshot !== capturedSnapshot || prismStorey.value !== selectedStorey || history.revision !== revision) throw new Error(input.kind === "round-column" ? "round-column.stale" : "beam.stale");
      };
      check();
      const authored = input.kind === "round-column" ? diff.entities?.added?.filter(row=>row.entity.name==="IFCCOLUMN") : undefined;
      if(input.kind === "round-column" && authored?.length !== 1)throw Error("column.section-unrepresentable");
      const staged = stageEdit(current, control, history, authored ? {columnSection:{product:authored[0]!.entity.id,kind:"round-column"}} : {});
      const edit = await history.executeAsync({ mutation: "applyDiff", diff }, revision, options, async (event, snapshot) => { await staged.inspect(event, snapshot); check(); });
      staged.publish();
      showEdit(current, history, edit);
    });
    return;
  }
  void operate("applying", async control => {
    const options = editControl(control);
    const original = source.history ? await source.history.readSnapshot(options) : source.snapshot;
    const diff = original.entities.length
      ? await runIfcIoSteps(insertIfc4x3WallSteps(original, { ...input, ...(storeyId === undefined ? {} : { storeyId }),
        guid: newIfcGlobalId(), containmentGuid: newIfcGlobalId() }), control, "wall-authoring")
      : createIfc4x3WallDiff(original, { ...input, firstId: 1n,
        guids: { project: newIfcGlobalId(), site: newIfcGlobalId(), building: newIfcGlobalId(), storey: newIfcGlobalId(),
          wall: newIfcGlobalId(), projectSite: newIfcGlobalId(), siteBuilding: newIfcGlobalId(),
          buildingStorey: newIfcGlobalId(), containment: newIfcGlobalId() },
        spatialNames: { project: text.projectDefault, site: text.siteDefault, building: text.buildingDefault, storey: text.storeyDefault },
      });
    const history = source.history ?? await IfcEditHistory.create(original, "persistedLocal", options);
    const staged = stageEdit(current, control, history);
    const edit = await history.executeAsync({ mutation: "applyDiff", diff }, history.revision, options, staged.inspect);
    staged.publish();
    showEdit(current, history, edit);
  });
};

extrusionForm.onsubmit = event => {
  event.preventDefault();
  const current = model;
  const source = current?.source;
  const target = current?.extrusionByProduct.get(entity.value);
  const numeric = extrusionDepth.valueAsNumber;
  const sectionSize = [beamSectionWidth.valueAsNumber, beamSectionHeight.valueAsNumber] as const;
  const radiusNumber = roundRadius.valueAsNumber, radiusText = roundRadius.value, depthText = extrusionDepth.value;
  if (!current || source?.edition !== "IFC4X3_ADD2" || !target) return;
  if (current.entities.get(entity.value)?.typeName === "IFCSLAB" && !target.section) return;
  const active = document.activeElement, origin = active instanceof HTMLElement && extrusionForm.contains(active) ? active : undefined;
  const selected = committedEntity;
  let moved = false, approvedSource: Model["source"] = source;
  const noteInteraction = (event: Event) => { if (event.isTrusted && event.target !== origin) moved = true; };
  if (origin) for (const type of ["pointerdown", "keydown", "focusin"]) document.addEventListener(type, noteInteraction, true);
  void operate("applying", async control => {
    const value = ifcReal(numeric);
    await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog, target.domain, value), control, "validate-extrusion-depth");
    const options = editControl(control);
    const retainedHistory=source.history, capturedSnapshot=source.snapshot;
    const history = retainedHistory ?? (capturedSnapshot ? await IfcEditHistory.create(capturedSnapshot, "persistedLocal", options) : undefined);
    if (!history) return;
    const revision = history.revision;
    const sectionKind = current.entities.get(entity.value)?.typeName;
    const columnSection = target.section && (sectionKind === "IFCCOLUMN" || sectionKind === "IFCBEAM" || sectionKind === "IFCSLAB" || sectionKind === "IFCWALL")
      ? { product: target.product, item: target.item, kind: sectionKind === "IFCWALL" ? "wall" as const : sectionKind === "IFCSLAB" ? "slab" as const : sectionKind === "IFCBEAM" ? "beam" as const : "column" as const } : undefined;
    const staged = stageEdit(current, control, history, { columnSection: target.roundColumn || target.hollowColumn ? {product:target.product,item:target.item,kind:"round-column"} : columnSection });
    let edit: IfcEditEvent | undefined;
    let normalizeRoundDraft: (() => void) | undefined;
    if (target.section) {
      const snapshot = await history.readSnapshot(options);
      const fresh = sectionKind === "IFCWALL" ? await inspectIfc4x3WallDimensions(snapshot,target.product,control).catch(failure=>{if(control.signal.aborted || !(failure instanceof Error) || !(failure.message.startsWith("duplicate.") || failure.message.startsWith("geometry.") || failure.message.startsWith("exchange.") || failure.message === "wall.dimensions-unavailable"))throw failure;throw Error("wall.dimensions-unavailable");}) : sectionKind === "IFCSLAB" ? await inspectIfc4x3SlabDimensions(snapshot,target.product,control) : await inspectExtrusionDepth(snapshot, target.product, target.item, control);
      if (model !== current || current.source !== source || entity.value !== String(target.product) ||
        history.revision !== revision || fresh?.item !== target.item || fresh?.section?.profile !== target.section.profile) throw Error(sectionKind === "IFCWALL" ? "wall.dimensions-unavailable" : "beam.section-unavailable");
      const width = ifcReal(sectionSize[0]), height = ifcReal(sectionSize[1]);
      await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog, fresh.section.width.domain, width), control, "validate-beam-width");
      await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog, fresh.section.height.domain, height), control, "validate-beam-height");
      const diff = beamDimensionsDiff(fresh, value, width, height);
      if (!diff.entities?.modified?.length) return;
      const checkSlab=()=>{control.signal.throwIfAborted();if((sectionKind==="IFCSLAB"||sectionKind==="IFCWALL")&&(model!==current||current.source!==source||source.history!==retainedHistory||source.snapshot!==capturedSnapshot||entity.value!==String(target.product)||history.revision!==revision))throw Error(sectionKind==="IFCWALL" ? "wall.dimensions-unavailable" : "slab.dimensions-unavailable");};
      edit = await history.executeAsync({ mutation: "applyDiff", diff }, revision, options, async(event,snapshot)=>{await staged.inspect(event,snapshot);checkSlab();});
    } else if (target.hollowColumn) {
      const checkCurrent=()=>{
        control.signal.throwIfAborted();
        if(model!==current||current.source!==source||source.history!==retainedHistory||source.snapshot!==capturedSnapshot||entity.value!==String(target.product)||history.revision!==revision)throw Error("column.section-unrepresentable");
      };
      const snapshot=await history.readSnapshot(options);
      const fresh=await inspectExtrusionDepth(snapshot,target.product,target.item,control);
      checkCurrent();
      if(fresh?.item!==target.item||fresh.hollowColumn?.profile!==target.hollowColumn.profile||fresh.hollowColumn.radius!==target.hollowColumn.radius||fresh.hollowColumn.thickness!==target.hollowColumn.thickness||fresh.value!==target.value)throw Error("column.section-unrepresentable");
      normalizeRoundDraft=()=>{
        if(extrusionDepth.value===depthText&&extrusionDepth.valueAsNumber===numeric)extrusionDepth.value=String(numeric);
        reconcileUnloadProtection();
      };
      if(numeric===fresh.value){normalizeRoundDraft();return;}
      edit=await history.executeAsync({mutation:"setEntityValue",id:fresh.item,index:fresh.index,path:[],value},revision,options,async(event,snapshot)=>{await staged.inspect(event,snapshot);checkCurrent();});
    } else if (target.roundColumn) {
      const checkCurrent=()=>{
        control.signal.throwIfAborted();
        if(model!==current||current.source!==source||source.history!==retainedHistory||source.snapshot!==capturedSnapshot||entity.value!==String(target.product)||history.revision!==revision)throw Error("column.section-unrepresentable");
      };
      const snapshot=await history.readSnapshot(options);
      const fresh=await inspectExtrusionDepth(snapshot,target.product,target.item,control);
      checkCurrent();
      if(fresh?.item!==target.item||fresh.roundColumn?.profile!==target.roundColumn.profile||fresh.roundColumn.radius.index!==target.roundColumn.radius.index||fresh.roundColumn.radius.value!==target.roundColumn.radius.value||fresh.value!==target.value)throw Error("column.section-unrepresentable");
      const radius=ifcReal(radiusNumber);
      await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog,fresh.roundColumn.radius.domain,radius),control,"validate-round-radius");
      checkCurrent();
      const diff=roundDimensionsDiff(fresh,value,radius);
      normalizeRoundDraft=()=>{
        if(roundRadius.value===radiusText&&roundRadius.valueAsNumber===radiusNumber)roundRadius.value=String(radiusNumber);
        if(extrusionDepth.value===depthText&&extrusionDepth.valueAsNumber===numeric)extrusionDepth.value=String(numeric);
        reconcileUnloadProtection();
      };
      if(!diff.entities?.modified?.length){normalizeRoundDraft();return;}
      edit=await history.executeAsync({mutation:"applyDiff",diff},revision,options,async(event,snapshot)=>{await staged.inspect(event,snapshot);checkCurrent();});
    } else {
      edit = await history.executeAsync({ mutation: "setEntityValue", id: target.item, index: target.index, path: [], value }, revision, options, staged.inspect);
    }
    staged.publish();
    showEdit(current, history, edit);
    approvedSource = current.source;
    normalizeRoundDraft?.();
  }).finally(() => {
    if (!origin) return;
    for (const type of ["pointerdown", "keydown", "focusin"]) document.removeEventListener(type, noteInteraction, true);
    if (moved || model !== current || current.source !== approvedSource || committedEntity !== selected || operation || document.activeElement !== document.body || extrusionForm.hidden || !origin.isConnected || (origin instanceof HTMLInputElement || origin instanceof HTMLButtonElement) && origin.disabled) return;
    origin.focus({preventScroll:true});
  });
};

diskRadius.oninput=()=>diskRadius.setCustomValidity("");
diskForm.onsubmit=event=>{
 event.preventDefault();const current=model,source=current?.source,id=committedEntity,target=current?.diskByProduct.get(id);
 if(!current||source?.edition!=="IFC4X3_ADD2"||!target||entity.value!==id)return;
 const value=diskRadius.valueAsNumber;
 if(!Number.isFinite(value)||value<=0||target.inner!==null&&value<=target.inner){diskRadius.setCustomValidity(locale==="de"?"Der Außenradius muss größer als der Innenradius und null sein.":"Outer radius must be positive and greater than the inner radius.");diskRadius.reportValidity();return;}
 const retained=source.history,captured=source.snapshot,revision=retained?.revision??0,submitted=diskRadius.value,version=formDraftVersions.get(diskForm)??0;
 void operate("applying",async control=>{
  const options=editControl(control),history=retained??(captured?await IfcEditHistory.create(captured,"persistedLocal",options):undefined);if(!history)return;
  const check=()=>{control.signal.throwIfAborted();if(model!==current||current.source!==source||source.history!==retained||source.snapshot!==captured||entity.value!==id||committedEntity!==id||history.revision!==revision)throw Error("disk.radius-unavailable")};
  check();const snapshot=await history.readSnapshot(options),fresh=await inspectDiskRadius(snapshot,target.product,target.item,control);check();
  if(!fresh||fresh.directrix!==target.directrix||fresh.index!==target.index||fresh.radius!==target.radius||fresh.inner!==target.inner)throw Error("disk.radius-unavailable");
  const diff=diskRadiusDiff(fresh,value);if(!diff.entities?.modified?.length){if((formDraftVersions.get(diskForm)??0)===version&&diskRadius.value===submitted)diskRadius.value=String(fresh.radius);reconcileUnloadProtection();return;}
  const staged=stageEdit(current,control,history,{diskRadius:{product:target.product,item:target.item}});
  const edit=await history.executeAsync({mutation:"applyDiff",diff},revision,options,async(event,snapshot)=>{await staged.inspect(event,snapshot);check()});
  staged.publish();showEdit(current,history,edit);
 });
};

stationStart.oninput=stationEnd.oninput=()=>{stationStart.setCustomValidity("");stationEnd.setCustomValidity("");};
stationForm.onsubmit=event=>{
 event.preventDefault();const current=model,source=current?.source,id=committedEntity,target=current?.stationByProduct.get(id);
 if(!current||source?.edition!=="IFC4X3_ADD2"||!target||entity.value!==id)return;
 const values=[stationStart.valueAsNumber,stationEnd.valueAsNumber] as const;
 const issue=sectionStationIssue(target,values);
 if(issue){
  stationEnd.setCustomValidity(issue==="section.station-span"
    ? (locale==="de"?"Der Abstand ist für die Krümmung der Achse zu groß.":"The station interval is too long for the axis curvature.")
    : (locale==="de"?"Beginn und Ende müssen innerhalb der Achse aufsteigend sein.":"Start and end must increase within the axis."));
  stationEnd.reportValidity();return;
 }
 const retained=source.history,captured=source.snapshot,revision=retained?.revision??0;
 void operate("applying",async control=>{
  const options=editControl(control),history=retained??(captured?await IfcEditHistory.create(captured,"persistedLocal",options):undefined);if(!history)return;
  const check=()=>{control.signal.throwIfAborted();if(model!==current||current.source!==source||source.history!==retained||source.snapshot!==captured||entity.value!==id||committedEntity!==id||history.revision!==revision)throw Error("section.station-unavailable")};
  check();const snapshot=await history.readSnapshot(options);const fresh=await inspectSectionStationEdit(snapshot,target.product,target.item,control);check();
  if(!fresh||fresh.directrix!==target.directrix||fresh.length!==target.length||fresh.curvature!==target.curvature||fresh.stations.some((slot,i)=>slot.id!==target.stations[i]!.id||slot.index!==target.stations[i]!.index||slot.value!==target.stations[i]!.value))throw Error("section.station-unavailable");
  const diff=sectionStationDiff(fresh,values);if(!diff.entities?.modified?.length){reconcileUnloadProtection();return;}
  const staged=stageEdit(current,control,history,{sectionStation:{product:target.product,item:target.item}});
  const edit=await history.executeAsync({mutation:"applyDiff",diff},revision,options,async(event,snapshot)=>{await staged.inspect(event,snapshot);check()});
  staged.publish();showEdit(current,history,edit);
 });
};

placementForm.onsubmit = event => {
  event.preventDefault();
  const current = model;
  const source = current?.source;
  const target = current?.placementByProduct.get(entity.value);
  if (!current || source?.edition !== "IFC4X3_ADD2" || !target) return;
  const coordinates = placementInput.map(input => input.valueAsNumber);
  if (coordinates.every((value, index) => value === target.coordinates[index])) return;
  void operate("applying", async control => {
    const value: IfcValue = { kind: "aggregate", value: coordinates.map(ifcReal) };
    await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog, target.domain, value), control, "validate-placement");
    const options = editControl(control);
    const history = source.history ?? await IfcEditHistory.create(source.snapshot, "persistedLocal", options);
    const staged = stageEdit(current, control, history, { product: String(target.product) });
    const edit = await history.executeAsync(localPlacementMutation(target, value), history.revision, options, staged.inspect);
    staged.publish();
    showEdit(current, history, edit);
  });
};

rotationForm.onsubmit = event => {
  event.preventDefault();
  const current = model;
  const source = current?.source;
  const target = current?.placementByProduct.get(entity.value);
  const degrees = rotationDegrees.valueAsNumber;
  if (!current || source?.edition !== "IFC4X3_ADD2" || !target || !Number.isFinite(degrees)) return;
  if (degrees % 360 === 0) { rotationDegrees.value = ""; reconcileUnloadProtection(); return; }
  void operate("applying", async control => {
    const options = editControl(control);
    const snapshot = source.history ? await source.history.readSnapshot(options) : source.snapshot;
    const mutation = await rotateIfc4x3LocalPlacement(snapshot, target.product, degrees * Math.PI / 180, control);
    if (!mutation) throw new Error("placement.rotation-unavailable");
    const history = source.history ?? await IfcEditHistory.create(snapshot, "persistedLocal", options);
    const staged = stageEdit(current, control, history, { product: String(target.product) });
    const edit = await history.executeAsync(mutation, history.revision, options, staged.inspect);
    staged.publish();
    showEdit(current, history, edit);
    rotationDegrees.value = "";
  });
};

slabRemoveConfirm.onchange = () => { slabRemoveButton.disabled = slabRemoveConfirm.disabled || !slabRemoveConfirm.checked; };
slabRemoveForm.onsubmit = event => {
  event.preventDefault();
  const current = model, source = current?.source, owner = openingOwner, revision = openingRevision;
  const inspected = slabOpeningRead, host = owner && current?.openingHosts?.get(owner);
  if (!current || source?.edition !== "IFC4X3_ADD2" || !owner || !host || !inspected || slabRemoveForm.hidden || !slabRemoveConfirm.checked || slabRemoveButton.disabled || entity.value !== owner || String(inspected.opening) !== owner || String(inspected.host) !== host) return;
  const retainedHistory = source.history, expected = retainedHistory?.revision ?? 0;
  if (revision !== expected) return;
  void operate("applying", async control => {
    const options = editControl(control);
    const original = retainedHistory ? await retainedHistory.readSnapshot(options) : source.snapshot;
    const diff = await removeIfc4x3RectangularSlabCut(original, { hostId: BigInt(host), openingId: BigInt(owner) }, control).catch(failure => {
      if (!control.signal.aborted && failure instanceof Error && failure.message.startsWith("slab-cut.")) throw new Error("slab-removal.unsupported", { cause: failure });
      throw failure;
    });
    const history = retainedHistory ?? await IfcEditHistory.create(original, "persistedLocal", options);
    if (model !== current || current.source !== source || source.history !== retainedHistory || entity.value !== owner || openingOwner !== owner || openingRevision !== expected || current.openingHosts?.get(owner) !== host || history.revision !== expected) throw new Error("slab-cut.stale");
    const staged = stageEdit(current, control, history, { product: host });
    const edit = await history.executeAsync({ mutation: "applyDiff", diff }, expected, options, staged.inspect);
    staged.publish();
    showEdit(current, history, edit);
  });
};

openingTitle.onclick = event => {
  if (operation && !openingAuthoring.open) event.preventDefault();
};

openingAuthoring.ontoggle = () => {
  const current = model;
  const source = current?.source;
  const owner = openingOwner;
  const revision = openingRevision;
  if (!openingAuthoring.open || !owner || !current || source?.edition !== "IFC4X3_ADD2") return;
  if (openingMode === "slab") {
    const host = current.openingHosts?.get(owner);
    if (!host || slabOpeningRead !== undefined) return;
    void operate("inspecting", async control => {
      const snapshot = source.history ? await source.history.readSnapshot(editControl(control)) : source.snapshot;
      let result: SlabOpeningInspection | null;
      try {
        result = await inspectIfc4x3SlabOpening(snapshot, { openingId: BigInt(owner), hostId: BigInt(host) }, control);
      } catch (failure) {
        if (!(failure instanceof Error) || !failure.message.startsWith("slab-opening.")) throw failure;
        result = null;
      }
      if (current === model && current.source === source && owner === openingOwner && revision === openingRevision) slabOpeningRead = result;
    });
    return;
  }
  if (openingMode !== "edit" || openingRead !== undefined) return;
  void operate("inspecting", async control => {
    const snapshot = source.history ? await source.history.readSnapshot(editControl(control)) : source.snapshot;
    const result = await runIfcIoSteps(inspectIfc4x3MovableOpeningSteps(snapshot, { openingId: BigInt(owner) }), control, "wall-opening-inspect");
    if (current !== model || owner !== openingOwner || revision !== openingRevision) return;
    openingRead = result ?? null;
    if (!result) return;
    setDefaultFillingThickness(result.thickness);
    const { position: { x, y, z }, length, thickness, height } = result;
    for (const [field, value] of [[openingX, x], [openingY, y], [openingZ, z], [openingLength, length], [openingThickness, thickness], [openingHeight, height]] as const) {
      field.value = String(value);
    }
  });
};

/** 📋 Display declared slab opening geometry and retained STEP identities. */
function showSlabOpening(inspection: SlabOpeningInspection | null | undefined): void {
  slabOpeningPreview.hidden = !inspection;
  if (!locale || !inspection || (inspection === shownSlabOpening && locale === shownSlabLocale)) return;
  shownSlabOpening = inspection;
  shownSlabLocale = locale;
  const text = labels[locale];
  const type = inspection.predefinedType === "RECESS" ? text.slabRecess
    : inspection.predefinedType === "OPENING" ? text.slabOpening
    : inspection.predefinedType === null || inspection.predefinedType === "NOTDEFINED" ? text.slabUnspecified : inspection.predefinedType;
  const fields: [string, string, string | number][] = [
    ["host", text.slabHost, "#" + inspection.host], ["relation", text.slabRelation, "#" + inspection.relation],
    ["type", text.slabType, type], ["shape", text.slabProfile, inspection.shape === "circle" ? text.slabCircle : text.slabRectangle],
    ["placement", text.slabPlacement, inspection.placementKind === "independent" ? text.slabIndependent : text.slabHostRelative],
    ["depth", text.slabDepth, inspection.depth],
  ];
  if (inspection.shape === "circle") fields.push(["radius", text.slabRadius, inspection.radius]);
  else fields.push(["width", text.slabProfileX, inspection.width], ["height", text.slabHeight, inspection.height]);
  const fragment = document.createDocumentFragment();
  for (const [field, label, value] of fields) {
    const title = document.createElement("dt");
    const detail = document.createElement("dd");
    title.textContent = label;
    if (field === "host") {
      const button = document.createElement("button");
      button.type = "button"; button.textContent = text.slabHostGo + " " + String(value);
      const opening = String(inspection.opening), host = String(inspection.host);
      button.onclick = () => requestNavigationSelection(host, button, () => committedEntity === opening &&
        model?.openingHosts?.get(opening) === host && !slabOpeningPreview.hidden && slabOpeningPreview.contains(button));
      detail.append(button);
    } else detail.textContent = String(value);
    detail.dataset.slabOpening = field;
    fragment.append(title, detail);
  }
  slabOpeningPreview.replaceChildren(fragment);
}

function labelOpeningFilling(): void {
  if (!locale) return;
  const text = labels[locale];
  const isWindow = openingFillingWindow.checked;
  element("opening-filling-title").textContent = isWindow ? text.windowFill : text.doorFill;
  element("opening-filling-apply").textContent = isWindow ? text.windowApply : text.doorApply;
  element("opening-filling-name-label").textContent = isWindow ? text.windowName : text.doorName;
  element("opening-filling-thickness-label").textContent = isWindow ? text.windowDepth : text.doorDepth;
}

function setDefaultFillingThickness(maximum: number): void {
  openingFillingThickness.value = String(Math.min(openingFillingWindow.checked ? 0.03 : 0.05, maximum));
}

openingFillingDoor.onchange = openingFillingWindow.onchange = () => {
  labelOpeningFilling();
  if (openingRead) setDefaultFillingThickness(openingRead.thickness);
};

openingFillingForm.onsubmit = event => {
  event.preventDefault();
  const current = model;
  const source = current?.source;
  const owner = openingOwner;
  const target = openingRead;
  if (!current || source?.edition !== "IFC4X3_ADD2" || openingFillingFields.disabled || !owner || !target || entity.value !== owner) return;
  const retainedHistory = source.history;
  const revision = retainedHistory?.revision ?? 0;
  if (openingRevision !== revision) return;
  const thickness = openingFillingThickness.valueAsNumber;
  const name = openingFillingName.value.trim();
  if (!Number.isFinite(thickness) || thickness <= 0 || thickness > target.thickness) {
    setStatus("doorThickness");
    return;
  }
  if (!name) return;
  const kind = openingFillingWindow.checked ? "window" : "door";
  void operate("applying", async control => {
    const options = editControl(control);
    const original = retainedHistory ? await retainedHistory.readSnapshot(options) : source.snapshot;
    const input = {
      hostId: target.hostId, openingId: BigInt(owner), relationGuid: newIfcGlobalId(), name, thickness,
    };
    const steps = kind === "window"
      ? insertIfc4x3WindowFillingSteps(original, { ...input, windowGuid: newIfcGlobalId() })
      : insertIfc4x3DoorFillingSteps(original, { ...input, doorGuid: newIfcGlobalId() });
    const diff = await runIfcIoSteps(steps, control, "opening-filling");
    const history = retainedHistory ?? await IfcEditHistory.create(original, "persistedLocal", options);
    if (model !== current || source.history !== retainedHistory || entity.value !== owner) throw new Error("door.stale");
    const staged = stageEdit(current, control, history, { product: String(target.hostId), openingRelation: target.relationId });
    const edit = await history.executeAsync({ mutation: "applyDiff", diff }, revision, options, staged.inspect);
    staged.publish();
    showEdit(current, history, edit);
  });
};

function openingOtherDraftsPending(current: Model): boolean {
  const disk=current.diskByProduct.get(entity.value);if(disk&&!diskForm.hidden&&numericGeometryDraftChanged(diskRadius,disk.radius))return true;
  const station=current.stationByProduct.get(entity.value);if(station&&!stationForm.hidden&&(numericGeometryDraftChanged(stationStart,station.stations[0].value)||numericGeometryDraftChanged(stationEnd,station.stations[1].value)))return true;
  const property = selectedProperty();
  if (property && propertyDraftChanged(property)) return true;
  const extrusion = current.extrusionByProduct.get(entity.value);
  if (extrusion && !extrusionForm.hidden && (numericGeometryDraftChanged(extrusionDepth, extrusion.value) || !!extrusion.section && (numericGeometryDraftChanged(beamSectionWidth, extrusion.section.width.value) || numericGeometryDraftChanged(beamSectionHeight, extrusion.section.height.value)) || !!extrusion.roundColumn && numericGeometryDraftChanged(roundRadius, extrusion.roundColumn.radius.value))) return true;
  const placement = current.placementByProduct.get(entity.value);
  return !!placement && !placementForm.hidden && placementInput.some((input, index) => numericGeometryDraftChanged(input, placement.coordinates[index])) || !rotationForm.hidden && (rotationDegrees.validity.badInput || rotationDegrees.value !== "");
}
function settleOpeningDraft(accept: boolean): void {
  const intent = openingDraftIntent;
  openingDraftIntent = undefined;
  if (diagnosticDialog.open) diagnosticDialog.close();
  if (!intent) return;
  const draft = captureDiagnosticDraft();
  const fresh = intent.origin.isConnected && !intent.origin.disabled && model === intent.owner && intent.owner.source === intent.source && editIdentity === intent.edit && committedEntity === intent.selected && entity.value === intent.selected && openingOwner === intent.selected && openingMode !== "edit" && !openingFields.disabled && (intent.owner.typePreview?.view ?? placedPreview(intent.owner)) === intent.view && pickGeneration === intent.generation && diagnosticDraftEpoch === intent.draftEpoch && textDraftEpoch === intent.textEpoch && documentName.value === intent.documentText && locale === intent.language && !!draft && sameDiagnosticDraft(intent.draft, draft) && !operation && !replaceModel.open && !draftChooser.open && !recoveryPanel.isOpen();
  if (accept && fresh) {
    resumingOpening = true;
    try { openingForm.requestSubmit(intent.origin); } finally { resumingOpening = false; }
  } else {
    if (accept && !fresh) setStatus("openingDraftStale");
    if (intent.origin.isConnected) intent.origin.focus();
  }
}
function requestOpeningDraft(owner: Model): void {
  if (!locale || diagnosticDialog.open) return;
  const draft = captureDiagnosticDraft(), documentText = documentName.value, origin = element<HTMLButtonElement>("opening-apply");
  if (!draft || documentText.length > diagnosticDraftLimit) { setStatus("openingDraftLimit"); return; }
  openingDraftIntent = { owner, source: owner.source, view: owner.typePreview?.view ?? placedPreview(owner), edit: editIdentity, selected: committedEntity, generation: pickGeneration, draftEpoch: diagnosticDraftEpoch, textEpoch: textDraftEpoch, draft, documentText, language: locale, origin };
  diagnosticMessage.textContent = locale === "de" ? "Das Erstellen der Öffnung kann nicht übernommene Eigenschafts- oder Geometrieeingaben verwerfen. Fortfahren?" : "Creating the opening may discard unapplied property or geometry input. Continue?";
  diagnosticKeep.textContent = labels[locale].findingKeep;
  diagnosticDiscard.textContent = locale === "de" ? "Fortfahren" : "Continue";
  diagnosticDialog.showModal();
  diagnosticKeep.focus();
}
openingForm.onsubmit = event => {
  event.preventDefault();
  const current = model;
  const source = current?.source;
  if (!locale || !current || source?.edition !== "IFC4X3_ADD2" || openingFields.disabled || !openingOwner || openingOwner !== entity.value) return;
  const text = labels[locale];
  const selectedId = BigInt(openingOwner);
  const target = openingMode === "edit" ? openingRead : undefined;
  if (openingMode !== "edit" && !resumingOpening && openingOtherDraftsPending(current)) { requestOpeningDraft(current); return; }
  const retainedHistory = source.history;
  const revision = retainedHistory?.revision ?? 0;
  if (openingMode === "edit" && (!target || openingRevision !== revision)) return;
  const input = {
    hostId: target?.hostId ?? selectedId,
    position: { x: openingX.valueAsNumber, y: openingY.valueAsNumber, z: openingZ.valueAsNumber },
    length: openingLength.valueAsNumber, thickness: openingThickness.valueAsNumber, height: openingHeight.valueAsNumber,
  };
  const submitted = captureSubmittedForm(current, openingForm);
  if (target && input.position.x === target.position.x && input.position.y === target.position.y && input.position.z === target.position.z &&
    input.length === target.length && input.thickness === target.thickness && input.height === target.height) { submitted.consumeEquivalent(); return; }
  void operate("applying", async control => {
    const options = editControl(control);
    const original = retainedHistory ? await retainedHistory.readSnapshot(options) : source.snapshot;
    const filling = target?.filling;
    let steps: ReturnType<typeof editIfc4x3WallOpeningSteps>;
    if (filling) {
      steps = moveIfc4x3FilledWallOpeningSteps(original, {
        hostId: input.hostId, openingId: selectedId, fillingId: filling.id, relationId: filling.relationId, position: input.position,
      });
    } else if (target) {
      steps = editIfc4x3WallOpeningSteps(original, { ...input, openingId: selectedId });
    } else {
      steps = insertIfc4x3WallOpeningSteps(original, { ...input, openingGuid: newIfcGlobalId(), relationGuid: newIfcGlobalId() });
    }
    const diff = await runIfcIoSteps(steps, control, "wall-opening").catch(error => {
      const messages = new Map([
        ["opening.input", text.openingInvalid],
        ["opening.outside-host", text.openingOutside],
        ["opening.overlap", text.openingOverlap],
        ["opening.limit", text.openingLimit],
        ["opening.unsupported-host", target ? text.openingEditUnsupported : text.openingUnsupported],
        ["opening.unsupported-opening", text.openingEditUnsupported],
        ["opening.shared", text.openingEditUnsupported],
        ["opening.unit-conversion", text.openingUnits],
      ]);
      const message = error instanceof Error ? messages.get(error.message) : undefined;
      if (message) throw new Error(message, { cause: error });
      throw error;
    });
    if (target && !diff.entities?.modified?.length) return;
    const history = retainedHistory ?? await IfcEditHistory.create(original, "persistedLocal", options);
    if (model !== current || source.history !== retainedHistory || entity.value !== String(selectedId)) throw new Error("door.stale");
    const staged = stageEdit(current, control, history, target ? { product: String(target.hostId), openingRelation: target.relationId } : { openingTextOwner: String(selectedId) });
    const edit = await history.executeAsync({ mutation: "applyDiff", diff }, revision, options, async (event, snapshot) => { await staged.inspect(event, snapshot); control.signal.throwIfAborted(); if (!submitted.fresh()) throw new Error("opening.stale"); });
    staged.publish();
    if (target) {
      openingRevision = history.revision;
      openingRead = target.filling ? { ...target, position: input.position } : { ...target, ...input };
      current.openingWork = Math.max(current.openingWork ?? 0, 8_000_000);
    }
    showEdit(current, history, edit);
    submitted.consume(edit);
  });
};

fillingDepthTitle.onclick = event => {
  if (operation && !fillingDepth.open) event.preventDefault();
};

fillingDepth.ontoggle = () => {
  const current = model;
  const source = current?.source;
  const owner = fillingDepthOwner;
  const revision = fillingDepthRevision;
  if (!fillingDepth.open || fillingDepthRead !== undefined || !owner || !current || source?.edition !== "IFC4X3_ADD2") return;
  void operate("inspecting", async control => {
    const snapshot = source.history ? await source.history.readSnapshot(editControl(control)) : source.snapshot;
    const result = await runIfcIoSteps(inspectIfc4x3FillingThicknessSteps(snapshot, { fillingId: BigInt(owner) }), control, "filling-depth-inspect");
    if (current !== model || current.source !== source || owner !== fillingDepthOwner || revision !== fillingDepthRevision) return;
    fillingDepthRead = result ?? null;
    if (result) fillingDepthValue.value = String(result.thickness);
  });
};

fillingDepthForm.onsubmit = event => {
  event.preventDefault();
  const current = model;
  const source = current?.source;
  const owner = fillingDepthOwner;
  const target = fillingDepthRead;
  if (!current || source?.edition !== "IFC4X3_ADD2" || fillingDepthFields.disabled || !owner || !target || entity.value !== owner) return;
  const retainedHistory = source.history;
  const revision = retainedHistory?.revision ?? 0;
  if (fillingDepthRevision !== revision) return;
  const thickness = fillingDepthValue.valueAsNumber;
  if (!Number.isFinite(thickness) || thickness <= 0 || thickness > target.maximumThickness) {
    setStatus("doorThickness");
    return;
  }
  if (thickness === target.thickness) { captureSubmittedForm(current, fillingDepthForm).consumeEquivalent(); return; }
  void operate("applying", async control => {
    const options = editControl(control);
    const original = retainedHistory ? await retainedHistory.readSnapshot(options) : source.snapshot;
    const { hostId, openingId, fillingId, relationId, thickness: expectedThickness } = target;
    const diff = await runIfcIoSteps(editIfc4x3FillingThicknessSteps(original, {
      hostId, openingId, fillingId, relationId, expectedThickness, thickness,
    }), control, "filling-depth-edit");
    if (!diff.entities?.modified?.length) return;
    const history = retainedHistory ?? await IfcEditHistory.create(original, "persistedLocal", options);
    if (model !== current || current.source !== source || entity.value !== owner) throw new Error("filling.stale");
    const staged = stageEdit(current, control, history, { product: owner });
    const edit = await history.executeAsync({ mutation: "applyDiff", diff }, revision, options, staged.inspect);
    staged.publish();
    fillingDepthRevision = history.revision;
    fillingDepthRead = { ...target, thickness };
    showEdit(current, history, edit);
  });
};

/** 📐 Binds the active slab form to its retained revision. */
function updateSlabCut(selection: string | undefined, locked: boolean): void {
  const source = model?.source;
  const owner = selection && source?.edition === "IFC4X3_ADD2" && !model?.typePreview ? selection : undefined;
  const revision = owner && source?.edition === "IFC4X3_ADD2" ? source.history?.revision ?? 0 : undefined;
  if (owner !== slabCutOwner || revision !== slabCutRevision) {
    slabCutOwner = owner;
    slabCutRevision = revision;
    slabCutRead = undefined;
    slabCutForm.reset();
    slabCut.open = false;
  }
  slabCut.hidden = !owner;
  slabCutForm.hidden = !slabCutRead;
  slabCutFields.disabled = locked || !slabCutRead;
  if (!locale) return;
  const text = labels[locale];
  slabCutTitle.textContent = text.slabCutTitle;
  element("slab-cut-x-label").textContent = text.slabCutX;
  element("slab-cut-y-label").textContent = text.slabCutY;
  element("slab-cut-length-label").textContent = text.slabCutLength;
  element("slab-cut-width-label").textContent = text.slabCutWidth;
  element("slab-cut-mode-label").textContent = text.slabCutMode;
  element("slab-cut-through-label").textContent = text.slabCutThrough;
  element("slab-cut-recess-label").textContent = text.slabCutRecess;
  element("slab-cut-depth-label").textContent = text.slabCutDepth;
  slabCutDepthField.hidden = !slabCutRecess.checked;
  slabCutDepth.disabled = !slabCutRecess.checked;
  element("slab-cut-create").textContent = text.slabCutApply;
  const note = slabCutRead === null ? text.slabCutUnavailable : !slabCutRead && operation?.kind === "inspecting" ? text.inspecting : "";
  if (slabCutNote.textContent !== note) slabCutNote.textContent = note;
}

slabCutMode.onchange = () => {
  slabCutDepthField.hidden = !slabCutRecess.checked;
  slabCutDepth.disabled = !slabCutRecess.checked;
};

slabCutTitle.onclick = event => {
  if (operation && !slabCut.open) event.preventDefault();
};

slabCut.ontoggle = () => {
  const current = model;
  const source = current?.source;
  const owner = slabCutOwner, revision = slabCutRevision;
  if (!slabCut.open || slabCutRead !== undefined || !owner || !current || source?.edition !== "IFC4X3_ADD2") return;
  void operate("inspecting", async control => {
    let target: SlabCutTarget | null;
    try {
      const snapshot = source.history ? await source.history.readSnapshot(editControl(control)) : source.snapshot;
      target = await inspectIfc4x3RectangularSlabCutTarget(snapshot, { hostId: BigInt(owner) }, control) ?? null;
      control.signal.throwIfAborted();
    } catch (failure) {
      if (control.signal.aborted || !(failure instanceof Error) || !failure.message.startsWith("slab-cut.")) {
        if (model === current && current.source === source && owner === slabCutOwner && revision === slabCutRevision) {
          slabCut.open = false;
          if (control.signal.aborted) slabCutTitle.focus();
        }
        throw failure;
      }
      target = null;
    }
    if (model !== current || current.source !== source || owner !== slabCutOwner || revision !== slabCutRevision) return;
    slabCutRead = target;
    if (target) {
      slabCutLength.value = String(target.length / 4);
      slabCutWidth.value = String(target.width / 4);
      slabCutDepth.value = String(target.depth / 2);
    }
  });
};

slabCutForm.onsubmit = event => {
  event.preventDefault();
  const current = model;
  const source = current?.source;
  const owner = slabCutOwner;
  const target = slabCutRead;
  if (!current || source?.edition !== "IFC4X3_ADD2" || slabCutFields.disabled || !owner || !target || entity.value !== owner) return;
  const retainedHistory = source.history;
  const revision = retainedHistory?.revision ?? 0;
  if (slabCutRevision !== revision) return;
  const position = { x: slabCutX.valueAsNumber, y: slabCutY.valueAsNumber };
  const length = slabCutLength.valueAsNumber, width = slabCutWidth.valueAsNumber;
  const recess = slabCutRecess.checked, depth = slabCutDepth.valueAsNumber;
  if (recess && (!Number.isFinite(depth) || depth <= 0 || depth >= target.depth)) { setStatus("slabCutDepthInvalid"); return; }
  if (![position.x, position.y, length, width].every(Number.isFinite) || length <= 0 || width <= 0) {
    setStatus("slabCutInvalid");
    return;
  }
  if (Math.abs(position.x) + length / 2 >= target.length / 2 || Math.abs(position.y) + width / 2 >= target.width / 2) {
    setStatus("slabCutOutside");
    return;
  }
  const capturedSnapshot = source.snapshot;
  if (!retainedHistory && !capturedSnapshot) throw new Error("slab-cut.stale");
  const command = { hostId: target.hostId, position, length, width, openingGuid: newIfcGlobalId(), relationGuid: newIfcGlobalId() };
  void operate("applying", async control => {
    const options = editControl(control);
    const history = retainedHistory ?? await IfcEditHistory.create(capturedSnapshot!, "persistedLocal", options);
    const original = await history.readSnapshot(options);
    const diff = recess ? await insertIfc4x3RectangularSlabRecess(original, { ...command, depth }, control) : await insertIfc4x3RectangularSlabCut(original, command, control);
    const check = () => {
      control.signal.throwIfAborted();
      if (model !== current || current.source !== source || source.history !== retainedHistory || source.snapshot !== capturedSnapshot || entity.value !== owner || slabCutOwner !== owner || slabCutRevision !== revision || history.revision !== revision) throw new Error("slab-cut.stale");
    };
    check();
    const staged = stageEdit(current, control, history, { product: owner });
    const edit = await history.executeAsync({ mutation: "applyDiff", diff }, revision, options, async (event, snapshot) => { await staged.inspect(event, snapshot); check(); });
    staged.publish();
    showEdit(current, history, edit);
  });
};

duplicateWallForm.onsubmit = event => {
  event.preventDefault();
  const current = model;
  const source = current?.source;
  const selected = current?.entities.get(entity.value);
  if (!current || source?.edition !== "IFC4X3_ADD2" || (selected?.typeName !== "IFCWALL" && selected?.typeName !== "IFCBEAM" && selected?.typeName !== "IFCCOLUMN" && selected?.typeName !== "IFCSLAB") || duplicateWall.hidden) return;
  const version = formDraftVersions.get(duplicateWallForm) ?? 0;
  const submitted = [duplicateX.value, duplicateY.value, duplicateX.validity.badInput, duplicateY.validity.badInput] as const;
  const consume = (edit: IfcEditEvent | undefined) => {
    if (edit && model === current && (formDraftVersions.get(duplicateWallForm) ?? 0) === version && duplicateX.value === submitted[0] && duplicateY.value === submitted[1] && duplicateX.validity.badInput === submitted[2] && duplicateY.validity.badInput === submitted[3] && dirtySelectionForms.delete(duplicateWallForm)) {
      diagnosticDraftEpoch++;
      reconcileUnloadProtection();
    }
  };
  const offset = { x: duplicateX.valueAsNumber, y: duplicateY.valueAsNumber };
  if (selected.typeName === "IFCBEAM" || selected.typeName === "IFCCOLUMN" || selected.typeName === "IFCSLAB") {
    const retainedHistory=source.history, capturedSnapshot=source.snapshot, revision=retainedHistory?.revision ?? 0, owner=entity.value, guid=newIfcGlobalId();
    if (!retainedHistory && !capturedSnapshot) return;
    void operate("applying", async control => {
      const options=editControl(control), history=retainedHistory ?? await IfcEditHistory.create(capturedSnapshot!, "persistedLocal", options);
      const snapshot=await history.readSnapshot(options);
      const diff=await (selected.typeName === "IFCSLAB" ? duplicateIfc4x3SlabDiff(snapshot,{slabId:selected.id,offset,guid},control) : selected.typeName === "IFCCOLUMN" ? duplicateIfc4x3ColumnDiff(snapshot,{columnId:selected.id,offset,guid,materialGuid:newIfcGlobalId()},control) : duplicateIfc4x3BeamDiff(snapshot,{beamId:selected.id,offset,guid,materialGuid:newIfcGlobalId()},control)).catch(failure=>{
        if(!control.signal.aborted && failure instanceof Error && failure.message.startsWith("duplicate.")) throw new Error(selected.typeName === "IFCSLAB" ? "slab-duplicate.unsupported" : selected.typeName === "IFCCOLUMN" ? "column-duplicate.unsupported" : "beam-duplicate.unsupported",{cause:failure});
        throw failure;
      });
      const check=()=>{ control.signal.throwIfAborted(); if(model!==current || current.source!==source || source.history!==retainedHistory || source.snapshot!==capturedSnapshot || entity.value!==owner || history.revision!==revision) throw new Error(selected.typeName === "IFCSLAB" ? "slab-duplicate.stale" : selected.typeName === "IFCCOLUMN" ? "column-duplicate.stale" : "beam.stale"); };
      check();
      const copied = diff.entities?.added?.find(row => row.entity.name === selected.typeName)?.entity.id;
      if (copied === undefined) throw Error(selected.typeName === "IFCSLAB" ? "slab-duplicate.unsupported" : selected.typeName === "IFCCOLUMN" ? "column-duplicate.unsupported" : "beam-duplicate.unsupported");
      const staged = stageEdit(current, control, history, { columnSection: { product: copied, kind: selected.typeName === "IFCSLAB" ? "slab" : selected.typeName === "IFCBEAM" ? "beam" : "column" } });
      const edit=await history.executeAsync({mutation:"applyDiff",diff},revision,options,async (event,snapshot)=>{await staged.inspect(event,snapshot);check();});
      staged.publish(); showEdit(current,history,edit); consume(edit);
    });
    return;
  }
  void operate("applying", async control => {
    const options = editControl(control);
    const snapshot = source.history ? await source.history.readSnapshot(options) : source.snapshot;
    const diff = await duplicateIfc4x3WallDiff(snapshot, { wallId: selected.id, offset, guid: newIfcGlobalId() }, control);
    const history = source.history ?? await IfcEditHistory.create(snapshot, "persistedLocal", options);
    const staged = stageEdit(current, control, history);
    const edit = await history.executeAsync({ mutation: "applyDiff", diff }, history.revision, options, staged.inspect);
    staged.publish();
    showEdit(current, history, edit);
    consume(edit);
  });
};

deleteApply.onclick = async () => {
  const current = model;
  const source = current?.source;
  const selected = current?.entities.get(entity.value);
  if (!current || source?.edition !== "IFC4X3_ADD2" || !selected || deleteApply.disabled) return;
  let committed = false;
  await operate("applying", async control => {
    const options = editControl(control);
    const snapshot = source.history ? await source.history.readSnapshot(options) : source.snapshot;
    const removedOpening = selected.typeName === "IFCOPENINGELEMENT"
      ? await removeWallOpeningDiff(snapshot, selected.id, control)
      : undefined;
    const diff = removedOpening?.diff ?? await deleteIfc4x3OccurrenceDiff(snapshot, selected.id, control);
    const history = source.history ?? await IfcEditHistory.create(snapshot, "persistedLocal", options);
    const staged = stageEdit(current, control, history, removedOpening ? { product: String(removedOpening.hostId) } : {});
    const edit = await history.executeAsync({ mutation: "applyDiff", diff }, history.revision, options, staged.inspect);
    staged.publish();
    showEdit(current, history, edit);
    committed = true;
  });
  if (committed) search.focus();
};

type SectionSettings = { enabled: boolean; axis: string; side: string; offset: string };

function openSectionForType(current: Model, id: string, view: Preview): void {
  const placedSection = {
    enabled: sectionEnabled.checked,
    axis: sectionAxis.value,
    side: sectionSide.value,
    offset: sectionOffset.value,
  };
  current.typePreview = { id, view, placedCamera: { ...camera }, placedSection };
  resetSection();
}

function closeTypePreview(current: Model): void {
  const preview = current.typePreview;
  if (!preview) return;
  Object.assign(camera, preview.placedCamera);
  current.typePreview = undefined;
  resetMeasurement(true);
  const { enabled, axis, side, offset } = preview.placedSection;
  sectionEnabled.checked = enabled;
  sectionAxis.value = axis;
  sectionSide.value = side;
  setSectionRange();
  sectionOffset.value = offset;
  updateSectionStatus();
  invalidatePreviewFrame();
}

const typePreviewCache = new WeakMap<Model, { source: Model["source"]; edit: object; textureMaps: boolean; id: string; slot: EntitySlot; view: Preview }>();
function activateTypePreview(current: Model, id: string, view: Preview): void {
 const { width, height } = canvas.getBoundingClientRect();
 const fitted = view.bounds && focusPreviewBounds(view, initialCamera, view.bounds, width, height);
 openSectionForType(current, id, view);
 Object.assign(camera, fitted ?? initialCamera);
 invalidatePreviewFrame();
 resetMeasurement(true);
 scheduleDraw();
}
typePreviewButton.onclick = () => {
  const current = model;
  const id = entity.value;
  const slot = current?.entities.get(id);
  if (typePreviewButton.disabled || !current || current.source.edition !== "IFC4X3_ADD2" || !slot?.typeProduct) return;
  if (current.typePreview) {
    closeTypePreview(current);
    updateControls();
    modelStatus();
    scheduleDraw();
    return;
  }
  const source = current.source, edit = editIdentity, textureMaps = current.hasTextureMaps, cached = typePreviewCache.get(current);
  if (cached && cached.source === source && cached.edit === edit && cached.textureMaps === textureMaps && cached.id === id && cached.slot === slot) {
    activateTypePreview(current, id, cached.view);
    updateControls();
    modelStatus();
    return;
  }
  if(cached)typePreviewCache.delete(current);
  void operate("previewing", async control => {
    const fresh = () => model === current && current.source === source && editIdentity === edit && current.hasTextureMaps === textureMaps && entity.value === id && current.entities.get(id) === slot && !current.typePreview;
    const check = () => { control.signal.throwIfAborted(); return fresh(); };
    if (!check()) return;
    const snapshot = source.history ? await source.history.readSnapshot(editControl(control)) : source.snapshot;
    if (!check()) return;
    let geometry = await previewIfc4x3Type(snapshot, slot.id, control);
    if (!check()) return;
    const textureSource=texturePreviewSource(current.original,control,source.history);
    geometry=await addCertifiedIfcTypeSolids(snapshot,slot.id,()=>check()?textureSource.read():Promise.resolve(undefined),geometry,control);
    if (!check()) return;
    const meshes = geometry.artifact ?? [];
    const framing = await frameModel(meshes, control);
    if (!check()) return;
    const texture = current.hasTextureMaps ? await prepareTextures(snapshot, meshes, control,textureSource) : undefined;
    if (!check()) return;
    const view = { meshes, ...framing, textures: texture?.textures, texture, findings: [...geometry.diagnostics, ...(texture?.findings ?? [])] };
    activateTypePreview(current, id, view);
    if (canRetainIfcTypeTextures(texture) && meshes.length && Number.isFinite(view.work) && view.work <= 16000 && view.work >= 0 && !view.findings.some(finding => finding.severity === "error")) typePreviewCache.set(current, { source, edit, textureMaps, id, slot, view });
  });
};

function diagnosticMetadataDiff(current: Model, diff: IfcDiff): boolean {
  const changes = diff.entities;
  if (diff.fileDescription || diff.fileSchema || changes?.added?.length || changes?.removed?.length) return false;
  return (changes?.modified ?? []).every(({ id, diff: change }) => {
    const { args } = change;
    if (change.name !== undefined || change.complex !== undefined || !args?.modified?.length || args.added?.length || args.removed?.length) return false;
    const entity = current.entities.get(String(id));
    const property = current.propertyById.get(id);
    return args.modified.every(({ index, value }) => {
      if (entity && (value.kind === "string" || value.kind === "unset")) {
        for (const slot of entity.fields.values()) if (slot.index === index) return true;
      }
      if (!property || property.index !== index) return false;
      const scalar = property.quantity ? value : value.kind === "typedValue" && value.value.name === property.type && value.value.items.length === 1 ? value.value.items[0] : undefined;
      return propertyScalar(property.kind, scalar, property.type) !== undefined;
    });
  });
}

function showEdit(current: Model, history: IfcEditHistory, event: IfcEditEvent | undefined, submittedGridText?: string): void {
  const previousEdit=editIdentity;
  const gridTag = event && currentGridAxisTagChange(current,event.diff);
  if (event) {
    if (model === current) { updateAcceptedEdits(true); editIdentity = {}; }
    if (event.diff.entities) lastTextSearch = undefined;
    current.source = { edition: "IFC4X3_ADD2", history };
    if (gridTag) {
      if (axisCache?.owner===current && axisCache.source===gridTag.state.source &&
          axisCache.edit===previousEdit && axisCache.revision===gridTag.state.revision) {
        const axisTag = gridTag.tag?.trim() ? gridTag.tag : undefined;
        const lines=axisCache.lines.map(line=>line.productId===gridTag.row.grid&&line.gridAxisId===gridTag.row.axis
          ? {...line,axisTag} : line);
        axisCache={...axisCache,source:current.source,edit:editIdentity,revision:history.revision,lines};
        scheduleDraw();
      }
      gridTag.row.tag=gridTag.tag;
      gridTag.state.source=current.source;
      gridTag.state.revision=history.revision;
      if (gridTag.state.selected===gridTag.row.axis && submittedGridText===gridAxisTag.value) {
        gridTag.state.conflict=false;
        gridAxisTag.value=gridTag.tag??"";
      }
      renderGridAxisPage(gridTag.state);
    }
    rememberAcceptedCommand(current, commandsFromIfcHistory([event])[0]!);
    if (event.diff.fileName) {
      current.fileName = event.diff.fileName;
      const fileName = current.fileName[0];
      showLoadedDocumentName(fileName?.kind === "string" ? fileName.value : "");
    }
    const changedSetNames = new Set<bigint>();
    for (const { id, diff } of event.diff.entities?.modified ?? []) {
      const property = current.propertyById.get(id);
      const nominal = property && diff.args?.modified?.find(change => change.index === property.index)?.value;
      if (property && nominal) {
        const previousKind = property.kind;
        if (!property.quantity) refreshPropertyNominal(property, nominal);
        if (previousKind !== "unset" && property.kind === "unset" && propertySelector.value === String(id)) propertySetType.value = "";
        const scalar = property.quantity ? nominal : nominal.kind === "unset" ? nominal : nominal.kind === "typedValue" && nominal.value.name === property.type ? nominal.value.items[0] : undefined;
        const value = propertyScalar(property.kind, scalar, property.type);
        if (value !== undefined) {
          property.value = value;
          if (propertySelector.value === String(id)) reflectProperty(property);
        }
      }
      const extrusion = current.extrusionByItem.get(id);
      const depth = extrusion && diff.args?.modified?.find(change => change.index === extrusion.index)?.value;
      if (extrusion?.item === id && depth?.kind === "real") {
        extrusion.value = ifcNumber(depth);
        if (String(extrusion.product) === entity.value) extrusionDepth.value = String(extrusion.value);
      }
      if (extrusion?.section?.profile === id) {
        for (const dimension of [extrusion.section.width, extrusion.section.height]) {
          const value = diff.args?.modified?.find(change => change.index === dimension.index)?.value;
          if (value?.kind === "real") dimension.value = ifcNumber(value);
        }
        if (String(extrusion.product) === entity.value) reflectBeamSection(extrusion.section);
      }
      if (extrusion?.roundColumn?.profile === id) {
        const value=diff.args?.modified?.find(change=>change.index===extrusion.roundColumn!.radius.index)?.value;
        if(value?.kind==="real")extrusion.roundColumn.radius.value=ifcNumber(value);
        if(String(extrusion.product)===entity.value)roundRadius.value=String(extrusion.roundColumn.radius.value);
      }
      const placement = current.placementByPoint.get(id);
      const coordinates = placement && placementCoordinates(diff.args?.modified?.find(change => change.index === placement.index)?.value);
      if (placement && coordinates) {
        placement.coordinates = coordinates;
        if (String(placement.product) === entity.value) reflectPlacement(placement);
      }
      const edited = current.entities.get(String(id));
      for (const [key, slot] of edited?.fields ?? []) {
        const replacement = diff.args?.modified?.find(change => change.index === slot.index);
        if (!replacement) continue;
        slot.value = replacement.value.kind === "string" ? replacement.value.value : undefined;
        if (key === "name" && (edited?.typeName === "IFCPROPERTYSET" || edited?.typeName === "IFCELEMENTQUANTITY")) changedSetNames.add(id);
      }
    }
    if (changedSetNames.size) {
      for (const option of propertySelector.options) {
        const property = current.propertyById.get(BigInt(option.value));
        if (property && changedSetNames.has(property.setId)) option.textContent = propertyLabel(property);
      }
    }
  }
  if (event && (gridTag || diagnosticMetadataDiff(current, event.diff) && diagnosticMetadataDiff(current, event.inverse))) reauthorizeDiagnostic(current, previousEdit);
  if (!event || event.diff.entities?.modified?.some(change => String(change.id) === entity.value)) readField();
  else updateControls();
  if (event?.diff.entities?.modified?.some(change => current.spatial?.parentById.has(String(change.id)))) showSpatialRows();
  if (search.value && event?.diff.entities) void findEntities();
}

function showEditionEdit(current: Model, change: EditionChange, command: EditionEdit): void {
  const previousEdit=editIdentity;
  if(model===current&&selectedPreviewBases.has(current))selectedPreviewStatus.textContent="";
  if(model===current){
    const handled="kind" in change&&(
      change.kind==="type-property"&&command.kind==="setPrivateTypeLabel"||
      change.kind==="property"&&command.kind==="setPrivateLabel"||
      change.kind==="property-scalar"&&command.kind==="setPrivateScalar"
    );
    if(!handled){
      const retainDraft="kind" in change&&(
        change.kind==="material-name"||change.kind==="type-material"||change.kind==="material-replacement"||
        change.kind==="column-depth"||change.kind==="wall-depth"
      )&&earlierProperties.hasDraft();
      if(retainDraft)earlierProperties.markStale();
      else earlierProperties.invalidate();
    }
  }
  if (model === current) { updateAcceptedEdits(true); editIdentity = {}; }
  rememberAcceptedCommand(current, command);
  reauthorizeDiagnostic(current, previousEdit);
  if ("kind" in change && (change.kind==="column-depth"||change.kind==="wall-depth"||change.kind==="type-property"||change.kind==="property"||change.kind==="property-scalar"||change.kind==="fork-property"||change.kind==="material-name"||change.kind==="type-material"||change.kind==="material-replacement")) { if(model===current)updateControls(); return; }
  if ("kind" in change) {
    current.fileName = [{ kind: "string", value: change.value }];
    showLoadedDocumentName(change.value);
    updateControls();
    return;
  }
  const slot = current.entities.get(String(change.id))?.fields.get(change.field ?? "name");
  if (slot) slot.value = change.value ?? undefined;
  lastTextSearch = undefined;
  readField();
  if (current.spatial?.parentById.has(String(change.id))) showSpatialRows();
  if (search.value) void findEntities();
}

function editField(value: { kind: "string"; value: string } | { kind: "unset" }): void {
  const current = model;
  const selected = current?.entities.get(entity.value);
  const key = field.value as TextField;
  const slot = selected?.fields.get(key);
  if (!current || !selected || !slot || (value.kind === "unset" && !slot.optional)) return;
  const source = current.source;
  if (source.edition !== "IFC4X3_ADD2") {
    if (!slot.editable) return;
    void operate("applying", async control => {
      const command: EditionEdit = { kind: key === "longName" ? "setLongName" : key === "tag" ? "setTag" : key === "objectType" ? "setObjectType" : key === "description" ? "setDescription" : "set", id: selected.id, value: value.kind === "string" ? value.value : null };
      const change = await source.session.edit(command, control);
      showEditionEdit(current, change, command);
    });
    return;
  }
  const domain = slot.domain;
  if (!domain) return;
  void operate("applying", async control => {
    if (value.kind === "string") {
      try { await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog, domain, value), control, "validate-field"); }
      catch (failure) {
        if (key === "longName" && failure instanceof Error && (failure.message === "ifc-domain-unicode" || failure.message === "ifc-domain-width")) throw new Error("ifc.long-name.invalid", { cause: failure });
        throw failure;
      }
    }
    const options = editControl(control);
    const history = source.history ?? await IfcEditHistory.create(source.snapshot, "persistedLocal", options);
    const event = await history.executeAsync({
      mutation: "setEntityValue", id: selected.id, index: slot.index, path: [], value,
    }, history.revision, options);
    showEdit(current, history, event);
  });
}

apply.onclick = () => editField({ kind: "string", value: name.value });
unset.onclick = () => editField({ kind: "unset" });

element<HTMLFormElement>("metadata-form").onsubmit = event => {
  event.preventDefault();
  const current = model;
  const source = current?.source;
  const previous = current?.fileName;
  if (!current || !source || !previous?.length) return;
  const value = documentName.value;
  if (source.edition !== "IFC4X3_ADD2") {
    void operate("applying", async control => {
      const command: EditionEdit = { kind: "setFileName", value };
      const change = await source.session.edit(command, control);
      showEditionEdit(current, change, command);
    });
    return;
  }
  const values: IfcValue[] = [{ kind: "string", value }, ...previous.slice(1)];
  void operate("applying", async control => {
    await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog, { kind: "named", name: "STRING" }, values[0]!), control, "validate-document-name");
    const options = editControl(control);
    const history = source.history ?? await IfcEditHistory.create(source.snapshot, "persistedLocal", options);
    const edit = await history.executeAsync({ mutation: "setFileName", values }, history.revision, options);
    showEdit(current, history, edit);
  });
};

async function stageEditionDepth(current:Model,view:Preview,scene:import("../../../../../📐️geometry/🟦️.ts").GeometryScene,representation:bigint,command:EditionEdit,control:OperationControl){const item=scene.meshes[0];if(scene.status!=="complete"||scene.issues.length||scene.meshes.length!==1||!item||item.representation!==representation||item.vertices.length!==8||item.triangles.length!==12||item.vertices.some(p=>p.length!==3||p.some(n=>!Number.isFinite(n)))||item.triangles.some(t=>t.length!==3||t.some(i=>!Number.isInteger(i)||i<0||i>=item.vertices.length)))throw Error("ifc.depth.geometry");const product=String(item.product),matching=view.meshes.filter(m=>String(m.productId)===product);if(matching.length>1||matching.length===1&&String(matching[0]!.entityId)!==String(representation)||matching.length===0&&(!(command.kind==="undo"||command.kind==="redo")||!view.limited))throw Error("ifc.depth.scene-owner");const replacement:IfcTriangleMesh={entityId:representation,productId:item.product,name:item.label,positions:item.vertices,indices:item.triangles.flat()},meshes=view.meshes.map(m=>m===matching[0]?replacement:m),framing=await frameModel(meshes,control),products=await productMeshes(meshes,control),loaded=selectedPreviewBases.get(current);let base=loaded?.base;if(base){const previous=base.meshes.filter(m=>String(m.productId)===product);if(previous.length>1||previous.length===1&&String(previous[0]!.entityId)!==String(representation))throw Error("ifc.depth.scene-owner");if(previous.length===1){const next=base.meshes.map(m=>m===previous[0]?replacement:m);base={...base,...await frameModel(next,control),meshes:next}}}control.signal.throwIfAborted();return (change:Extract<EditionChange,{kind:"column-depth"|"wall-depth"}>)=>{if(current.typePreview)closeTypePreview(current);if(current.isolation)closeIsolation(current);current.visibility=undefined;current.placed={...view,...framing,meshes};current.productMeshes=products;showEditionEdit(current,change,command);if(loaded&&base)selectedPreviewBases.set(current,{...loaded,base,edit:editIdentity});scheduleDraw()}}
function clearDepthDraft():void {if(depthInput.value!==""){depthInput.value="";diagnosticDraftEpoch++;refreshUnloadProtection();}}
function depthDraftValue():string|undefined {const raw=depthInput.value.trim(),decimal=locale==="de"?raw.replace(",","."):raw,value=/^\d+$/.test(decimal)?decimal+".":decimal;return value.length<=128&&/^(?:\d+\.\d*|\d*\.\d+)(?:[Ee][+-]?\d+)?$/.test(value)&&Number.isFinite(Number(value))&&Number(value)>0?value:undefined;}
depthInput.addEventListener("input",updateControls);depthInput.addEventListener("keydown",event=>{if(event.key==="Enter"&&!event.isComposing&&!depthApply.disabled){event.preventDefault();depthApply.click();}});
depthInspect.onclick=()=>{const current=model,source=current?.source,id=committedEntity,view=current?.placed,generation=pickGeneration,edit=editIdentity,visibility=current?.visibility,isolation=current?.isolation,typeView=current?.typePreview,loaded=current&&selectedPreviewBases.get(current);if(!current||!source||source.edition==="IFC4X3_ADD2"||!id||!view||!source.session.revision)return;const revision=source.session.revision,requestId=crypto.randomUUID(),fresh=()=>model===current&&current.source===source&&current.placed===view&&committedEntity===id&&entity.value===id&&pickGeneration===generation&&editIdentity===edit&&current.visibility===visibility&&current.isolation===isolation&&current.typePreview===typeView&&selectedPreviewBases.get(current)===loaded;depthInspectionValue={kind:"reading"};updateDepthInspection();void operate("inspecting",async control=>{try{const wall=isEarlierWallDepth(source.edition,current.entities.get(id)?.typeName);const result=await (wall?source.session.inspectWallDepthAtRevision(revision,BigInt(id),requestId,control):source.session.inspectColumnDepthAtRevision(revision,BigInt(id),requestId,control));if(!fresh()||source.session.revision!==result.revision)return;updateControls();const matches=view.meshes.filter(m=>String(m.productId)===id);if(matches.length!==1||matches[0]!.entityId!==result.representation)throw Error("ifc.depth.scene-owner");let unit:string;if(result.kind==="wall-depth-inspection"){wallDepthUnits.set(current,{product:id,unit:result.unit});unit=depthLengthSymbol(result.unit)}else{columnDepthUnits.set(current,{product:id,revision:result.revision,unit:result.unit,editScope:result.editScope});unit=depthLengthSymbol(result.unit)}updateControls();depthInspectionValue={kind:"value",text:result.value+" "+unit};updateDepthInspection()}catch(error){if(fresh()){updateControls();depthInspectionValue=control.signal.aborted?undefined:{kind:"unavailable"};updateDepthInspection()}if(control.signal.aborted)throw error}})};depthApply.onclick=()=>{if(depthApply.disabled||!depthDraftValue())return;const current=model,source=current?.source,view=current?.placed,id=committedEntity,generation=pickGeneration,edit=editIdentity,visibility=current?.visibility,isolation=current?.isolation,typeView=current?.typePreview,loaded=current&&selectedPreviewBases.get(current),value=depthDraftValue()!;if(!current||!source||source.edition==="IFC4X3_ADD2"||!view||!id||!source.session.revision)return;const revision=source.session.revision,fresh=()=>model===current&&current.source===source&&current.placed===view&&committedEntity===id&&entity.value===id&&pickGeneration===generation&&editIdentity===edit&&current.visibility===visibility&&current.isolation===isolation&&current.typePreview===typeView&&selectedPreviewBases.get(current)===loaded;void operate("applying",async control=>{const product=BigInt(id);if(isEarlierWallDepth(source.edition,current.entities.get(id)?.typeName)){const command={kind:"setWallDepth",product,value:source.edition==="IFC4"&&value.startsWith(".")?"0"+value:value} as const;if(await source.session.setWallDepthStagedAtRevision(revision,command,(scene,representation)=>stageEditionDepth(current,view,scene,representation,command,control),fresh,control))clearDepthDraft();}else{const nativeValue=readColumnDepthLexeme(value);if(nativeValue===undefined)return;const command={kind:"setColumnDepth",product,value:nativeValue} as const;if(await source.session.setColumnDepthStagedAtRevision(revision,command,(scene,representation)=>stageEditionDepth(current,view,scene,representation,command,control),fresh,control))clearDepthDraft();}})};
function replayEdit(kind: "undoing" | "redoing"): void {
  const current = model;
  if (!current || selectedProperty()?.kind === "unset" && propertySetType.value !== "") return;
  const source = current.source;
  if (source.edition !== "IFC4X3_ADD2") {
    void operate(kind, async control => {
      const command: EditionEdit = {kind:kind==="undoing"?"undo":"redo"};
      const view=current.placed,id=committedEntity,generation=pickGeneration,edit=editIdentity,visibility=current.visibility,isolation=current.isolation,typeView=current.typePreview,loaded=selectedPreviewBases.get(current),fresh=()=>model===current&&current.source===source&&current.placed===view&&committedEntity===id&&entity.value===id&&pickGeneration===generation&&editIdentity===edit&&current.visibility===visibility&&current.isolation===isolation&&current.typePreview===typeView&&selectedPreviewBases.get(current)===loaded;
      const stage=async(scene:import("../../../../../📐️geometry/🟦️.ts").GeometryScene,representation:bigint)=>{if(!view||!fresh())throw Error("ifc.depth.stale");return stageEditionDepth(current,view,scene,representation,command,control)};const change=await source.session.historyDepthStaged(command.kind as "undo"|"redo",stage,fresh,control);
      if(change&&!("kind" in change&&(change.kind==="column-depth"||change.kind==="wall-depth")))showEditionEdit(current,change,command);
    });
    return;
  }
  const history = source.history;
  if (!history) return;
  const submittedGridText=gridAxisTag.value;
  void operate(kind, async control => {
    const options = editControl(control);
    const staged = stageEdit(current, control, history);
    const event = kind === "undoing" ? await history.undoAsync(history.revision, options, staged.inspect) : await history.redoAsync(history.revision, options, staged.inspect);
    staged.publish();
    showEdit(current, history, event, submittedGridText);
  });
}

function settleHistoryIntent(accept: boolean): void {
  const intent = historyIntent;
  historyIntent = undefined;
  if (diagnosticDialog.open) diagnosticDialog.close();
  if (!intent) return;
  const draft = captureDiagnosticDraft(historyDraftLimit - intent.documentText.length);
  const fresh = intent.origin.isConnected && !intent.origin.disabled && model === intent.owner && intent.owner.source === intent.source && editIdentity === intent.edit && committedEntity === intent.selected && entity.value === intent.selected && (intent.owner.typePreview?.view ?? placedPreview(intent.owner)) === intent.view && pickGeneration === intent.generation && diagnosticDraftEpoch === intent.draftEpoch && textDraftEpoch === intent.textEpoch && documentName.value === intent.documentText && !!draft && sameDiagnosticDraft(intent.draft, draft) && !operation && !replaceModel.open && !draftChooser.open && !recoveryPanel.isOpen();
  if (accept && fresh) { clearDepthDraft(); replayEdit(intent.kind); }
  else { if (accept && !fresh) setStatus("historyStale"); if (intent.origin.isConnected) intent.origin.focus(); }
}
function requestHistory(kind: "undoing" | "redoing", origin: HTMLButtonElement): void {
  const owner = model;
  if (!owner || !locale || origin.disabled || operation || diagnosticDialog.open) return;
  if (!hasPendingTextEdit() && !diagnosticDraftPending(owner)) { replayEdit(kind); return; }
  const documentText = documentName.value;
  const draft = captureDiagnosticDraft(historyDraftLimit - documentText.length);
  if (!draft) { setStatus("historyDraftLimit"); return; }
  historyIntent = { owner, source: owner.source, view: owner.typePreview?.view ?? placedPreview(owner), edit: editIdentity, selected: committedEntity, generation: pickGeneration, draftEpoch: diagnosticDraftEpoch, textEpoch: textDraftEpoch, draft, documentText, kind, origin };
  diagnosticMessage.textContent = locale === "de" ? "Rückgängig oder Wiederholen kann nicht übernommene Eingaben verwerfen. Fortfahren?" : "Undo or redo may discard unapplied input. Continue?";
  diagnosticKeep.textContent = labels[locale].findingKeep;
  diagnosticDiscard.textContent = locale === "de" ? "Fortfahren" : "Continue";
  diagnosticDialog.showModal();
  diagnosticKeep.focus();
}
undo.onclick = () => requestHistory("undoing", undo);
redo.onclick = () => requestHistory("redoing", redo);
document.addEventListener("keydown", event => {
  if (event.defaultPrevented || event.isComposing || event.altKey || !(event.ctrlKey || event.metaKey)) return;
  const target = event.target;
  if (target instanceof Element && (target.closest("input, textarea, select") ||
    (target instanceof HTMLElement && target.isContentEditable))) return;
  const key = event.key.toLowerCase();
  const action = key === "z" ? (event.shiftKey ? redo : undo)
    : key === "y" && event.ctrlKey && !event.metaKey && !event.shiftKey ? redo : undefined;
  if (!action || action.disabled || document.querySelector("dialog[open]")) return;
  event.preventDefault();
  action.click();
});

function nativeFilename(source: string): string {
  const basename = source.split(/[\\/]/).at(-1)?.trim().replace(/[<>:"|?*\u0000-\u001f]/g, "_");
  if (!basename || basename === "." || basename === "..") return "model.ifc";
  return /\.ifc$/i.test(basename) ? basename : basename + ".ifc";
}

function download(blob: Blob, filename: string): void {
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = filename;
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

async function validateSourceScalar(ifcType: string, value: IfcValue, control: IfcIoControl): Promise<boolean> {
  try {
    await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog, { kind: "named", name: ifcType }, value), control, "source-property-domain");
    return value.kind !== "real" || !propertyMeasureError(ifcType, ifcNumber(value));
  } catch (error) {
    control.signal?.throwIfAborted();
    if (error instanceof Error && error.message.startsWith("ifc-domain-")) return false;
    throw error;
  }
}

async function exportModel(current: Model, control: OperationControl): Promise<Blob> {
  const source = current.source;
  if (source.edition !== "IFC4X3_ADD2") return source.session.save(control);
  if (!source.history?.canUndo) {
    await ifcCheckpoint(control, "export-original", current.original.size, current.original.size);
    return current.original;
  }
  const plan = await planIfc4x3SourceHistory(source.history, control);
  if (plan) {
    const decoded = await readIfcUtf8(current.original.stream(), current.original.size, control);
    const edits = await inspectIfc4x3Source(decoded, plan, control, validateSourceScalar);
    const patched = edits && await spliceIfc4x3SourceBlob(current.original, decoded, edits, control);
    if (patched) return patched;
  }
  const snapshot = await source.history.readSnapshot(editControl(control));
  const chunks: Blob[] = [];
  for await (const chunk of writeIfc4x3StepChunks(snapshot, control)) chunks.push(new Blob([chunk]));
  return new Blob(chunks, { type: "application/x-ifc" });
}

function saveModel(compressed: boolean): void {
  const current = model;
  if (!current) return;
  void operate("saving", async control => {
    const filename = nativeFilename(current.filename);
    const file = await exportModel(current, control);
    const output = compressed ? await writeIfcZip(file, ifcZipMemberName(current.filename, filename), control) : file;
    control.signal.throwIfAborted();
    download(output, compressed ? filename.replace(/\.ifc$/i, ".ifczip") : filename);
  });
}

save.onclick = () => saveModel(false);
saveZip.onclick = () => saveModel(true);

function updatePreviewDownload(): void {
  const shown = rendered;
  downloadPreview.disabled = !locale || !!operation || !!frame || !!pendingFrame ||
    !model || shown?.input.owner !== model || shown.view !== (model.typePreview?.view ?? placedPreview(model)) ||
    !shown.faces.length && !shown.visibleAxisLines;
}

downloadPreview.onclick = () => {
  const current = model;
  if (!current || downloadPreview.disabled) return;
  const filename = nativeFilename(current.filename).replace(/\.ifc$/i, "-view.png");
  void operate("savingPreview", async ({signal}) => {
    let abort: (() => void) | undefined;
    try {
      signal.throwIfAborted();
      const blob = await new Promise<Blob | null>((resolve, reject) => {
        abort = () => reject(signal.reason);
        signal.addEventListener("abort", abort, { once: true });
        canvas.toBlob(resolve, "image/png");
      });
      signal.throwIfAborted();
      if (!blob?.size || blob.type !== "image/png") throw Error("preview.png");
      download(blob, filename);
    } finally {
      if (abort) signal.removeEventListener("abort", abort);
    }
  });
};

function* lastPaintedFirst(length: number): Generator<number> {
  for (let index = length - 1; index >= 0; index--) yield index;
}

function inputSnapAvailable():boolean{return measuring&&snapEnabled&&!surfaceEdges&&!wireframe;}


function clearKeyboardVertex(keepAnchor=false):void{const restore=document.activeElement===measureVertexUse;keyboardSelection=undefined;measureVertexMarker.hidden=true;measureVertexUse.disabled=true;if(!keepAnchor)keyboardAnchor=undefined;if(restore)canvas.focus({preventScroll:true});}
function keyboardFrameReady():boolean{const shown=rendered;return !!shown&&shown.width===canvas.width&&shown.height===canvas.height&&shown.view===(model?.typePreview?.view??placedPreview(model))&&sameFrameInput(shown.input,frameInput());}
function keyboardVertexValid():boolean{const state=keyboardSelection;return !!state&&state.frame===rendered&&keyboardFrameReady()&&inputSnapAvailable()&&measureTarget.value!=='grid'&&!operation&&surfaceMeasurementAvailable();}
function showKeyboardVertex():void{if(!keyboardVertexValid()){clearKeyboardVertex();updateMeasurement();return;}const vertex=keyboardSelection!.vertices[keyboardSelection!.index]!;measureVertexMarker.style.left=(canvas.offsetLeft+canvas.clientLeft+vertex.screen[0]*canvas.clientWidth/canvas.width)+'px';measureVertexMarker.style.top=(canvas.offsetTop+canvas.clientTop+vertex.screen[1]*canvas.clientHeight/canvas.height)+'px';measureVertexMarker.hidden=false;keyboardIssue=undefined;updateMeasurement();}
function cycleKeyboardVertex(direction:1|-1):void{if(!inputSnapAvailable()||!surfaceMeasurementAvailable()||measureTarget.value==='grid'||operation||keyboardPending)return;if(keyboardVertexValid()){const state=keyboardSelection!;state.index=(state.index+direction+state.vertices.length)%state.vertices.length;showKeyboardVertex();return;}clearKeyboardVertex(true);const shown=rendered,generation=++pickGeneration;if(!shown||shown.width!==canvas.width||shown.height!==canvas.height||!sameFrameInput(shown.input,frameInput())){keyboardIssue='none';updateMeasurement();return;}const valid=()=>generation===pickGeneration&&keyboardPending?.generation===generation&&rendered===shown&&keyboardFrameReady()&&shown.view===(model?.typePreview?.view??placedPreview(model))&&sameFrameInput(shown.input,frameInput())&&inputSnapAvailable()&&measureTarget.value!=='grid'&&!operation;const steps=visibleVertexCandidates({...shown,surfaceEdges});keyboardPending={frame:shown,generation};keyboardIssue=undefined;updateMeasurement();let checked=0;const advance=()=>{if(!valid()){steps.return({kind:'unavailable',vertices:[]});if(keyboardPending?.generation===generation){keyboardPending=undefined;keyboardIssue=undefined;updateMeasurement();}return;}const until=performance.now()+6;let result=steps.next();while(!result.done){if(++checked%256===0&&performance.now()>=until){hostContinuations.schedule(advance,0,'ifc-keyboard-vertex');return;}result=steps.next();}keyboardPending=undefined;if(result.value.kind!=='ready'||!result.value.vertices.length){keyboardIssue=result.value.kind==='limited'?'limited':'none';clearKeyboardVertex();updateMeasurement();return;}const vertices=result.value.vertices,prior=keyboardAnchor&&sameFrameInput(keyboardAnchor.input,shown.input)?vertices.findIndex(v=>v.point.every((n,i)=>n===keyboardAnchor!.point[i])):-1,index=prior>=0?(prior+direction+vertices.length)%vertices.length:direction===1?0:vertices.length-1;keyboardSelection={frame:shown,vertices,index};showKeyboardVertex();};advance();}
function useKeyboardVertex():void{if(!keyboardVertexValid())return;const state=keyboardSelection!,point=[...state.vertices[state.index]!.point] as Point;keyboardAnchor={input:state.frame.input,point};clearKeyboardVertex(true);keyboardIssue=undefined;measured=measured.length===1?[measured[0]!,point]:[point];measureLastKind='vertex';updateMeasurement();scheduleDraw();}

function pickFace(clientX: number, clientY: number): void {
  clearKeyboardVertex();keyboardPending=undefined;keyboardIssue=undefined;
  const generation = ++pickGeneration;
  const shown = rendered;
  const isMeasure = measuring;
  const valid = () => generation === pickGeneration && shown === rendered && shown?.view === (isMeasure ? model?.typePreview?.view ?? placedPreview(model) : placedPreview(model)) && (isMeasure || !model?.typePreview) &&
    shown?.width === canvas.width && shown?.height === canvas.height && sameFrameInput(shown?.input,frameInput()) && (isMeasure ? !operation && measurementAvailable() : !entity.disabled);
  if (!shown || !valid() || !canvas.clientWidth || !canvas.clientHeight) return;
  const box = canvas.getBoundingClientRect();
  const x = (clientX - box.left - canvas.clientLeft) * canvas.width / canvas.clientWidth;
  const y = (clientY - box.top - canvas.clientTop) * canvas.height / canvas.clientHeight;
  if(isMeasure&&measureTarget.value==="grid"){
    const point=measureReferenceGrid(shown.gridTargets,x,y,6*shown.pixelRatio);
    if(!point){updateMeasurement(true);return;}
    measured=measured.length===1?[measured[0]!,point]:[point];measureLastKind=undefined;
    updateMeasurement();scheduleDraw();return;
  }
  const edge = (from: Point, to: Point, nextX: number, nextY: number) => (to[0] - from[0]) * (nextY - from[1]) - (to[1] - from[1]) * (nextX - from[0]);
  const candidates = shown.pickIndex?.candidates(x, y) ?? lastPaintedFirst(shown.faces.length);
  let next = candidates.next(), visited = 0;
  const pick = () => {
    if (!valid()) return;
    const until = performance.now() + 6;
    while (!next.done) {
      if (visited % 256 === 0 && performance.now() >= until) {
        hostContinuations.schedule(pick, 0, "ifc-viewport-pick");
        return;
      }
      const faceIndex=next.value;
      const { points: [a, b, c], paint, target } = shown.faces[faceIndex]!;
      visited++;
      next = candidates.next();
      if (paint.opacity === 0) continue;
      const area = edge(a, b, c[0], c[1]);
      if (Math.abs(area) < 1e-6) continue;
      const ab = edge(a, b, x, y), bc = edge(b, c, x, y), ca = edge(c, a, x, y), sign = Math.sign(area);
      if (sign * ab < 0 || sign * bc < 0 || sign * ca < 0) continue;
      if (isMeasure) {
        const point = shown.projection.unproject(x, y, (bc * a[2] + ca * b[2] + ab * c[2]) / area);
        if (!point.every(Number.isFinite)) { updateMeasurement(true); return; }
        const finish=(chosen:Point,fallback=false)=>{if(!valid())return;measured=measured.length===1?[measured[0]!,chosen]:[chosen];measureLastKind=inputSnapAvailable()?(fallback?"fallback":"vertex"):undefined;updateMeasurement();scheduleDraw();};
        if(inputSnapAvailable()){
          const steps=snapVisibleVertexSteps({...shown,surfaceEdges},faceIndex,x,y);let checked=0;
          const advance=()=>{if(!valid()){steps.return(undefined);return;}const until=performance.now()+6;let result=steps.next();while(!result.done){if(++checked%256===0&&performance.now()>=until){hostContinuations.schedule(advance,0,"ifc-vertex-snap");return;}result=steps.next();}finish(result.value??point,result.value===undefined);};advance();
        }else finish(point);
      } else if (target && target !== committedEntity) {
        requestOrdinarySelection(target,canvas,valid);
      }
      return;
    }
    if (isMeasure) updateMeasurement(true);
    else if(shown.gridTargets.length){
      const target=pickReferenceGrid(shown.gridTargets,x,y,6*shown.pixelRatio);
      if(target&&target!==committedEntity)requestOrdinarySelection(target,canvas,valid);
    }
  };
  pick();
}

function fitVisiblePreview():Camera|undefined {
  const current=model,view=current&&(current.typePreview?.view??placedPreview(current));
  if(!current||!view)return;
  const axes = activeAxis(current), gridIsolation = !!current.isolation && current.entities.get(current.isolation.id)?.typeName === "IFCGRID";
  const framing = view.work > 0 && view.meshes.length || gridIsolation && hasVisibleAxis(current, axes) ? view : hasVisibleAxis(current, axes) ? axes?.framing??view : lowerWireFraming(current,view);
  if(!framing||!Number.isFinite(framing.radius)||!(framing.radius>0)||!framing.center.every(Number.isFinite))return;
  const min: Point = [...framing.bounds.min], max: Point = [...framing.bounds.max];
  if (axes && framing === view) {
    for (const [id, grid] of axes.gridBounds) {
      if (!axisProductVisible(current, id)) continue;
      for (const dimension of [0, 1, 2] as const) {
        min[dimension] = Math.min(min[dimension], grid.min[dimension]);
        max[dimension] = Math.max(max[dimension], grid.max[dimension]);
      }
    }
  }
  if(![...min,...max].every(Number.isFinite)||min.some((value,index)=>value>max[index]!)||!min.some((value,index)=>value<max[index]!))return;
  const {width,height}=canvas.getBoundingClientRect();
  if(!Number.isFinite(width)||!Number.isFinite(height)||!(width>0)||!(height>0))return;
  const next=focusPreviewBounds(framing,camera,{min,max},width,height);
  return next&&[next.yaw,next.pitch,next.zoom,next.panX,next.panY].every(Number.isFinite)?next:undefined;
}
const viewport = connectViewportInput(canvas, camera, scheduleDraw, pickFace, () => { pickGeneration++; },fitVisiblePreview);
for (const [id, action] of Object.entries(viewport.actions)) element(id).onclick = action;
pan.onclick = () => { pan.setAttribute("aria-pressed", String(viewport.togglePan())); };
fit.onclick = viewport.fit;
focusSelection.onclick = () => {
  const current = model;
  const view = placedPreview(current);
  const bounds = current && selectionBounds(current, entity.value);
  if (!current || !view || !bounds || focusSelection.disabled) return;
  const box = canvas.getBoundingClientRect(),framing=activeAxis(current)?.framing??lowerWireFraming(current,view)??view;
  const next = focusPreviewBounds(framing, camera, bounds, box.width, box.height);
  if (!next) return;
  Object.assign(camera, next);
  invalidatePreviewFrame();
  scheduleDraw();
};
viewDirection.onchange = () => viewport.setDirection(viewDirection.value);

function activeSection(current: Model): SectionPlane | undefined {
  if (current.source.edition === "IFC4X3_ADD2" && sectionEnabled.checked && (current.typePreview?.view ?? placedPreview(current))?.meshes.length) {
    return { axis: sectionAxis.value as SectionPlane["axis"], side: sectionSide.value as SectionPlane["side"], offset: sectionFocusOffset(Number(sectionOffset.value), Number(sectionOffset.min), Number(sectionOffset.max)) };
  }
}

async function sectionSelectionBounds(meshes: readonly IfcTriangleMesh[], id: string, plane: SectionPlane, yieldControl: () => Promise<void>, signal?: AbortSignal, progress?: (work: number) => void): Promise<MeshBounds | undefined> {
 let work = 0, bounds: MeshBounds | undefined;
 const checkpoint = async () => { signal?.throwIfAborted(); progress?.(work); await yieldControl(); signal?.throwIfAborted(); };
 signal?.throwIfAborted();
 for (const mesh of meshes) {
  if (++work % 256 === 0) await checkpoint();
  if (String(mesh.productId ?? mesh.entityId) !== id) continue;
  for (let i = 0; i < mesh.indices.length; i += 3) {
   const triangle = [mesh.positions[mesh.indices[i]!]!, mesh.positions[mesh.indices[i + 1]!]!, mesh.positions[mesh.indices[i + 2]!]!] as [Point, Point, Point];
   for (const face of clipSectionTriangle(triangle, plane)) for (const vertex of face) {
    const point = vertex.position;
    if (!bounds) bounds = { min: [...point], max: [...point] };
    else for (let axis = 0; axis < 3; axis++) {
     bounds.min[axis] = Math.min(bounds.min[axis]!, point[axis]!);
     bounds.max[axis] = Math.max(bounds.max[axis]!, point[axis]!);
    }
   }
   if (++work % 256 === 0) await checkpoint();
  }
 }
 signal?.throwIfAborted();
 return bounds;
}

type SectionFocus = { model: Model; view: Preview; id: string; plane: SectionPlane; controller: AbortController; pending: boolean; cancelled: boolean; work: number; bounds?: MeshBounds };
let sectionFocus: SectionFocus | undefined;
const sectionFocusControl = document.createElement("button");
sectionFocusControl.type = "button";
sectionFocusControl.id = "section-focus-control";
sectionFocusControl.hidden = true;
focusSelection.insertAdjacentElement("afterend", sectionFocusControl);
sectionFocusControl.onclick = () => {
 const entry = sectionFocus;
 if (!entry) return;
 if (entry.pending) { entry.controller.abort(); entry.pending = false; entry.cancelled = true; updateControls(); }
 else if (entry.cancelled) { cancelSectionFocus(); updateControls(); }
};
function cancelSectionFocus(): void {
 const previous = sectionFocus;
 sectionFocus = undefined;
 previous?.controller.abort();
}
function updateSectionFocusLabel(): void {
 const pending = sectionFocus?.pending === true;
 focusSelection.setAttribute("aria-busy", String(pending));
 sectionFocusControl.hidden = !pending && !sectionFocus?.cancelled;
 if (locale) sectionFocusControl.textContent = pending ? (locale === "de" ? "Berechnung abbrechen" : "Cancel calculation") : (locale === "de" ? "Berechnung wiederholen" : "Retry calculation");
 if (locale) focusSelection.textContent = labels[locale].focusSelection + (pending ? " · " + sectionFocus!.work : "");
}
function sameFocusPlane(a: SectionPlane | undefined, b: SectionPlane): boolean {
 return !!a && a.axis === b.axis && a.side === b.side && a.offset === b.offset;
}
function selectionBounds(current: Model, id: string): MeshBounds | undefined {
 const view = placedPreview(current);
 if (current.typePreview || current.visibility?.hidden.has(id) || !view) { cancelSectionFocus(); return; }
 const axisBounds=(!current.isolation||current.isolation.id===id)?activeAxis(current)?.gridBounds.get(id):undefined;
 const bounds = view.productBounds.get(id) ?? (directrixCache?.selected===id&&directrixVisible(current,view,directrixCache)?directrixCache.bounds:axisBounds);
 const plane = activeSection(current);
 if (!bounds || !plane) { cancelSectionFocus(); return bounds; }
 if (!Number.isFinite(plane.offset)) { cancelSectionFocus(); return; }
 let entry = sectionFocus;
 if (!entry || entry.model !== current || entry.view !== view || entry.id !== id || !sameFocusPlane(plane, entry.plane)) {
  cancelSectionFocus();
  const job: SectionFocus = { model: current, view, id, plane: {...plane}, controller: new AbortController(), pending: true, cancelled: false, work: 0 };
  sectionFocus = job;
  const finish = (result?: MeshBounds) => {
   if (sectionFocus !== job) return;
   if (model !== current || placedPreview(current) !== view || current.typePreview || current.visibility?.hidden.has(id) || entity.value !== id || !sameFocusPlane(activeSection(current), job.plane)) {
    cancelSectionFocus(); updateControls(); return;
   }
   if (job.cancelled) return;
   job.pending = false;
   job.bounds = result;
   const focused = document.activeElement === sectionFocusControl;
   updateControls();
   if (focused) (result ? focusSelection : canvas).focus();
  };
  void sectionSelectionBounds(view.meshes, id, job.plane, () => hostContinuations.yieldContinuation(), job.controller.signal, work => {
   if (sectionFocus === job) { job.work = work; updateSectionFocusLabel(); }
  }).then(finish, () => finish());
  entry = job;
 }
 return entry.pending ? undefined : entry.bounds;
}


async function deriveIsolationPreview(current: Model, visible: Preview, products: Model["productMeshes"], id: string, control: OperationControl): Promise<Preview> {
    const grid = current.entities.get(id)?.typeName === "IFCGRID" && !current.visibility?.hidden.has(id) ? activeAxis(current)?.gridBounds.get(id) : undefined;
    if (grid) {
      control.signal.throwIfAborted();
      const min: Point = [...grid.min], max: Point = [...grid.max];
      const center = min.map((value, axis) => value / 2 + max[axis]! / 2) as Point;
      const radius = Math.hypot(...max.map((value, axis) => value / 2 - min[axis]! / 2));
      if (!Number.isFinite(radius) || !(radius > 0) || !center.every(Number.isFinite)) throw new Error("visibility.empty-selection");
      return { ...visible, meshes: [], meshBounds: new Map(), productBounds: new Map(), textures: new Map(), bounds: { min, max }, center, radius, work: 0 };
    }
    const children = current.spatial?.childrenById;
    const selected = new Set([id]);
    let visited = 0;
    const pending = children?.has(id) ? [id] : [];
    while (pending.length) {
      for (const child of children?.get(pending.pop()!) ?? []) {
        if (++visited % 1024 === 0) await ifcCheckpoint(control, "isolate-hierarchy", visited, 0);
        if (selected.has(child)) continue;
        selected.add(child);
        if (children?.has(child)) pending.push(child);
      }
    }
    const known = selected.size === 1 ? products.get(id) : undefined;
    const meshes = known ? [known] : [];
    if (!known) {
      for (const [index, mesh] of visible.meshes.entries()) {
        if (index % 1024 === 0) await ifcCheckpoint(control, "isolate-products", index, visible.meshes.length);
        if (mesh.productId !== undefined && selected.has(String(mesh.productId))) meshes.push(mesh);
      }
    }
    if (!meshes.length) throw new Error("visibility.empty-selection");
    const framing = await frameModel(meshes, control);
    const textures = new Map<IfcTriangleMesh, ViewTexture>();
    if (visible.textures?.size) {
      for (const [index, mesh] of meshes.entries()) {
        if (index % 1024 === 0) await ifcCheckpoint(control, "isolate-textures", index, meshes.length);
        const texture = visible.textures.get(mesh);
        if (texture) textures.set(mesh, texture);
      }
    }
    control.signal.throwIfAborted();
    return { ...visible, ...framing, meshes, textures };
}

function closeIsolation(current: Model): void {
  const previous = current.isolation;
  if (!previous) return;
  current.isolation = undefined;
  Object.assign(camera, previous.camera);
  const { enabled, axis, side, offset } = previous.placedSection;
  sectionEnabled.checked = enabled;
  sectionAxis.value = axis;
  sectionSide.value = side;
  setSectionRange();
  sectionOffset.value = offset;
  updateSectionStatus();
}

isolate.onclick = () => {
  const current = model;
  const id = entity.value;
  if (!current || isolate.disabled) return;
  if (current.isolation) {
    closeIsolation(current);
    resetMeasurement();
    updateControls();
    modelStatus();
    scheduleDraw();
    return;
  }
  const restoreFocus = document.activeElement === isolate, source = current.source;
  let moved = false;
  const noteInteraction = (event: Event) => { if (event.isTrusted && event.target !== isolate) moved = true; };
  if (restoreFocus) for (const type of ["pointerdown", "keydown", "focusin"]) document.addEventListener(type, noteInteraction, true);
  void operate("isolating", async control => {
    const visible = placedPreview(current)!;
    const isolated = await deriveIsolationPreview(current,visible,current.productMeshes,id,control);
    control.signal.throwIfAborted();
    const placedSection = { enabled: sectionEnabled.checked, axis: sectionAxis.value, side: sectionSide.value, offset: sectionOffset.value };
    current.isolation = { id, camera: { ...camera }, view: isolated, placedSection };
    setSectionRange();
    resetMeasurement();
    viewport.fit();
  }).finally(() => {
    if (!restoreFocus) return;
    for (const type of ["pointerdown", "keydown", "focusin"]) document.removeEventListener(type, noteInteraction, true);
    if (moved || model !== current || current.source !== source || committedEntity !== id || operation || document.activeElement !== document.body) return;
    (isolate.isConnected && !isolate.disabled && !isolate.hidden ? isolate : canvas).focus({preventScroll:true});
  });
};
measure.onclick = () => {
  if (measure.disabled) return;
  measuring = !measuring;
  if (measuring && canvas.dataset.pan === "true") pan.click();
  resetMeasurement();
  scheduleDraw();
};
measureSnap.onclick = () => {if(measureSnap.disabled)return;snapEnabled=!snapEnabled;pickGeneration++;keyboardPending=undefined;keyboardIssue=undefined;clearKeyboardVertex();updateMeasurement();scheduleDraw();};
measureClear.onclick = () => { resetMeasurement(); scheduleDraw(); };
measureTarget.onchange = () => { if (!measureTarget.disabled) { resetMeasurement(); scheduleDraw(); } };
measureCenter.onclick = () => {
  const box = canvas.getBoundingClientRect();
  pickFace(box.left + canvas.clientLeft + canvas.clientWidth / 2, box.top + canvas.clientTop + canvas.clientHeight / 2);
};
measureVertexPrevious.onclick=()=>cycleKeyboardVertex(-1);measureVertexNext.onclick=()=>cycleKeyboardVertex(1);measureVertexUse.onclick=useKeyboardVertex;
canvas.addEventListener("keydown", event => {
  if (!measuring || event.defaultPrevented || event.isComposing || event.repeat || event.altKey || event.ctrlKey || event.metaKey) return;
  if(event.key.toLowerCase()==="v"&&!measureVertexNext.disabled){cycleKeyboardVertex(event.shiftKey?-1:1);}
  else if(event.shiftKey)return;
  else if (event.key === "Enter" && !measureCenter.disabled) {if(keyboardVertexValid())useKeyboardVertex();else measureCenter.click();}
  else if (event.key === "Escape" && !measure.disabled) {measure.click();measure.focus({ preventScroll: true });}
  else return;
  event.preventDefault();
});
const inspectorWidthPreference = "ifc-standalone-inspector-width";
function resizeInspector(): void {
  workspace.style.setProperty("--inspector-width", inspectorWidth.value + "%");
  inspectorWidth.setAttribute("aria-valuetext", inspectorWidth.value + "%");
  scheduleDraw();
}
try {
  const preferred = Number(localStorage.getItem(inspectorWidthPreference));
  if (Number.isInteger(preferred) && preferred >= Number(inspectorWidth.min) && preferred <= Number(inspectorWidth.max)) {
    inspectorWidth.value = String(preferred);
    resizeInspector();
  }
} catch {}
inspectorWidth.oninput = resizeInspector;
inspectorWidth.onchange = () => {
  try { localStorage.setItem(inspectorWidthPreference, inspectorWidth.value); } catch {}
};

const capPanel=element<HTMLDivElement>("advanced-cap-panel"),capButton=element<HTMLButtonElement>("advanced-cap-show"),capStop=element<HTMLButtonElement>("advanced-cap-stop"),capCanvas=element<HTMLCanvasElement>("advanced-cap-canvas"),capStatus=element<HTMLParagraphElement>("advanced-cap-status");
let capController:AbortController|undefined;
let capStamp:{owner:Model;source:ModelSource;edit:object;selected:string;snapshot:IfcSnapshot}|undefined;
let capState:{kind:"idle"|"working"|"failed"|"cancelled"}|{kind:"done";faceId:bigint;space:"local"|"world"}={kind:"idle"};
const capWords=()=>locale==="de"?{show:"Geprüfte Originalfläche zeigen",stop:"Flächenprüfung abbrechen",working:"Originalfläche und Lage werden geprüft …",done:(id:bigint,space:"local"|"world")=>"Originalfläche #"+id+(space==="world"?" in Weltkoordinaten.":" in lokalen Koordinaten; Lage und Stil ungeprüft.")+" Körper und übrige Begrenzungen ungeprüft; nicht zum Messen.",failed:"Keine geprüfte Originalfläche verfügbar.",cancelled:"Flächenprüfung abgebrochen."}:{show:"Show verified authored face",stop:"Cancel face check",working:"Checking the authored face and placement …",done:(id:bigint,space:"local"|"world")=>"Authored face #"+id+(space==="world"?" in world coordinates.":" in local coordinates; placement and style unvalidated.")+" Solid and remaining trims unvalidated; not for measurement.",failed:"No verified authored face is available.",cancelled:"Face check cancelled."};
function localizeCapPanel():void{const words=capWords();capPanel.lang=locale??"";capButton.textContent=words.show;capStop.textContent=words.stop;capStatus.textContent=capState.kind==="idle"?"":capState.kind==="done"?words.done(capState.faceId,capState.space):words[capState.kind];if(capState.kind==="done")capCanvas.setAttribute("aria-label",words.done(capState.faceId,capState.space));else capCanvas.removeAttribute("aria-label");}
function capEligible(owner:Model|undefined,selected:string):owner is Model{return !!(locale&&owner&&owner.source.edition==="IFC4X3_ADD2"&&!owner.source.history&&/^\d+$/u.test(selected)&&committedEntity===selected&&(!operation||operation.kind==="saving"||operation.kind==="savingPreview")&&owner.placed.findings.some(f=>f.code==="geometry.unsupported-item"&&f.message.includes("IFCADVANCEDBREP")&&f.entityIds.some(id=>String(id)===selected)));}
function resetCapPanel():void{const owner=model,selected=entity.value,eligible=capEligible(owner,selected);if(eligible&&capStamp?.owner===owner&&capStamp.source===owner.source&&capStamp.edit===editIdentity&&capStamp.selected===selected&&owner.source.edition==="IFC4X3_ADD2"&&owner.source.snapshot===capStamp.snapshot){localizeCapPanel();return;}capController?.abort();capController=undefined;capStamp=eligible&&owner.source.edition==="IFC4X3_ADD2"&&!owner.source.history?{owner,source:owner.source,edit:editIdentity,selected,snapshot:owner.source.snapshot}:undefined;capState={kind:"idle"};capCanvas.hidden=true;capPanel.hidden=!eligible;capStop.hidden=true;capButton.disabled=false;localizeCapPanel();}
function refreshCapPanel():void{if(!capStamp||!capEligible(model,entity.value)||model!==capStamp.owner||model.source!==capStamp.source||editIdentity!==capStamp.edit||entity.value!==capStamp.selected||model.source.edition!=="IFC4X3_ADD2"||model.source.snapshot!==capStamp.snapshot)resetCapPanel();}
capStop.onclick=()=>{capController?.abort();capController=undefined;capStop.hidden=true;capButton.disabled=false;capCanvas.hidden=true;capState={kind:"cancelled"};localizeCapPanel();};
capButton.onclick=()=>{const owner=model,source=owner?.source,selected=entity.value,edit=editIdentity;if(!capEligible(owner,selected)||!source||source.edition!=="IFC4X3_ADD2"||source.history)return;const snapshot=source.snapshot;capController?.abort();const controller=new AbortController();capController=controller;capStamp={owner,source,edit,selected,snapshot};const current=()=>{if(controller.signal.aborted||capController!==controller||!capEligible(model,entity.value)||model!==owner||owner.source!==source||source.snapshot!==snapshot||source.history||editIdentity!==edit||entity.value!==selected)throw Error("cap.stale");};capCanvas.hidden=true;capButton.disabled=true;capStop.hidden=false;capState={kind:"working"};localizeCapPanel();
 void (async()=>{const local=await inspectCapPanel(snapshot,owner.original,BigInt(selected),controller.signal);current();let positions:readonly (readonly number[])[]=local.positions,axis=local.axis,space:"local"|"world"="local";try{if(owner.original.size>250000)throw Error("cap.world-limit");const text=await owner.original.text();current();const result=await readIfcAuthoredCapWorld(text,BigInt(selected),local.faceId,{signal:controller.signal,current,progress:()=>current()});current();const triangle=result.triangles[0]!,a=result.positions[triangle[0]!]!,b=result.positions[triangle[1]!]!,c=result.positions[triangle[2]!]!,u=a.map((x,i)=>b[i]!-x),v=a.map((x,i)=>c[i]!-x),normal=[u[1]!*v[2]!-u[2]!*v[1]!,u[2]!*v[0]!-u[0]!*v[2]!,u[0]!*v[1]!-u[1]!*v[0]!];const worldAxis=normal.map(Math.abs).indexOf(Math.max(...normal.map(Math.abs)));if(worldAxis<0||!normal.every(Number.isFinite))throw Error("cap.projection");positions=result.positions;axis=worldAxis;space="world";}catch{current();}current();const context=capCanvas.getContext("2d");if(!context)throw Error("cap.canvas");const xAxis=(axis+1)%3,yAxis=(axis+2)%3,xs=positions.map(p=>p[xAxis]!),ys=positions.map(p=>p[yAxis]!),minX=Math.min(...xs),maxX=Math.max(...xs),minY=Math.min(...ys),maxY=Math.max(...ys),span=Math.max(maxX-minX,maxY-minY),scale=200/span,cx=minX/2+maxX/2,cy=minY/2+maxY/2;if(!(span>0)||![span,scale,cx,cy].every(Number.isFinite))throw Error("cap.bounds");current();context.clearRect(0,0,240,240);context.fillStyle="#78b3c9";context.strokeStyle="#183a48";context.lineWidth=2;context.beginPath();positions.forEach((point,index)=>{const x=120+(point[xAxis]!-cx)*scale,y=120-(point[yAxis]!-cy)*scale;if(index===0)context.moveTo(x,y);else context.lineTo(x,y);});context.closePath();context.fill();context.stroke();capCanvas.hidden=false;capState={kind:"done",faceId:local.faceId,space};localizeCapPanel();})().catch(()=>{if(!controller.signal.aborted&&capController===controller){capState={kind:"failed"};localizeCapPanel();}}).finally(()=>{if(capController===controller){capController=undefined;capStop.hidden=true;capButton.disabled=false;}});
};
window.addEventListener("resize", scheduleDraw);
updateControls();

/** 🗣️ Publish the authoritatively selected locale after the editor module loads. */
export function activateIfcEditor(): void {
  language.onchange?.(new Event("change"));
}
