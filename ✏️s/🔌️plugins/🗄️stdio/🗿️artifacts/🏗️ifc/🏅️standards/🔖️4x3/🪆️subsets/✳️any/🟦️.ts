/** 🏗️ IFC4X3_ADD2 declarations, reversible editing and explicit artifact exchange. */
export {IFC4X3_SCHEMA_IDENTIFIER,IFC4X3_GRAPH_SCHEMA,IFC4X3_DOCUMENT_SCHEMA} from "./🧬️schema/📸️snapshot/🟦️.ts";
export type {Ifc4x3Snapshot} from "./🧬️schema/📸️snapshot/🟦️.ts";
export {ifc4x3TemplateCatalog,ifc4x3Template,ifc4x3TemplateApplicability,ifc4x3TemplateKindLabel} from "./🧬️schema/🏷️templates/🟦️.ts";
export type {IfcTemplateCatalog as Ifc4x3TemplateCatalog,IfcTemplate as Ifc4x3Template,IfcTemplateEntry as Ifc4x3TemplateEntry,IfcTemplateKind as Ifc4x3TemplateKind,IfcTemplateSimpleKind as Ifc4x3TemplateSimpleKind,IfcTemplateApplicability as Ifc4x3TemplateApplicability} from "./🧬️schema/🏷️templates/🟦️.ts";
export {ifc4x3MvdCatalog,ifc4x3MvdEntityScope,ifc4x3MvdConceptScope,ifc4x3MvdLabel} from "./🧬️schema/👁️mvd/🟦️.ts";
export type {Ifc4x3MvdId,Ifc4x3MvdLocale,Ifc4x3MvdEntry,Ifc4x3MvdScope,Ifc4x3MvdCatalog} from "./🧬️schema/👁️mvd/🟦️.ts";
export {ifc4x3MvdDeclarations,ifc4x3MvdDeclarationsAsync,ifc4x3MvdHeaderMutation,ifc4x3MvdHeaderMutationAsync} from "./🧬️schema/👁️mvd/header.ts";
export type {Ifc4x3MvdSelection,Ifc4x3MvdDeclaration} from "./🧬️schema/👁️mvd/header.ts";
export {validateIfcBodyTessellation,ifcBodyTessellationDefinition} from './🧬️schema/👁️mvd/🧩️concepts/🔺️tessellation/🟦️.ts';
export {validateIfcBodySweptSolid,ifcBodySweptSolidDefinition} from './🧬️schema/👁️mvd/🧩️concepts/🌊️swept-solid/🟦️.ts';
export type {IfcBodySweptSolidRequest,IfcBodySweptSolidReport} from './🧬️schema/👁️mvd/🧩️concepts/🌊️swept-solid/types.ts';
export {validateIfcBodyAdvancedSweptSolid,ifcBodyAdvancedSweptSolidDefinition} from './🧬️schema/👁️mvd/🧩️concepts/🌪️advanced-swept-solid/🟦️.ts';
export type {IfcBodyAdvancedSweptSolidRequest,IfcBodyAdvancedSweptSolidReport} from './🧬️schema/👁️mvd/🧩️concepts/🌪️advanced-swept-solid/types.ts';
export {validateIfcBodySurfaceModel,ifcBodySurfaceModelDefinition} from './🧬️schema/👁️mvd/🧩️concepts/🫧️surface-model/🟦️.ts';
export type {IfcBodySurfaceModelRequest,IfcBodySurfaceModelReport} from './🧬️schema/👁️mvd/🧩️concepts/🫧️surface-model/types.ts';
export {validateIfcBodyClipping,ifcBodyClippingDefinition} from './🧬️schema/👁️mvd/🧩️concepts/✂️clipping/🟦️.ts';
export type {IfcBodyClippingRequest,IfcBodyClippingReport} from './🧬️schema/👁️mvd/🧩️concepts/✂️clipping/types.ts';
export {validateIfcBodyBrep,ifcBodyBrepDefinition} from './🧬️schema/👁️mvd/🧩️concepts/🧊️brep/🟦️.ts';
export type {IfcBodyBrepRequest,IfcBodyBrepReport} from './🧬️schema/👁️mvd/🧩️concepts/🧊️brep/types.ts';
export {validateIfcBodyAdvancedBrep,ifcBodyAdvancedBrepDefinition} from './🧬️schema/👁️mvd/🧩️concepts/💎️advanced-brep/🟦️.ts';
export type {IfcBodyAdvancedBrepRequest,IfcBodyAdvancedBrepReport} from './🧬️schema/👁️mvd/🧩️concepts/💎️advanced-brep/types.ts';
export {validateIfcAlignmentTerminal,ifcAlignmentTerminalDefinition} from './🧬️schema/👁️mvd/🧩️concepts/📐️alignment/🟦️.ts';
export {validateIfcAlignmentDirectCounterpart,ifcAlignmentDirectDefinition} from './🧬️schema/👁️mvd/🧩️concepts/📐️alignment/direct.ts';
export type {IfcAlignmentDirectRequest,IfcAlignmentDirectReport,IfcAlignmentDirectTarget,IfcAlignmentDirectTargetReport,IfcAlignmentDirectDiagnostic,IfcAlignmentDirectDiagnosticCode} from './🧬️schema/👁️mvd/🧩️concepts/📐️alignment/direct-types.ts';
export type {IfcAlignmentLayoutKind,IfcAlignmentTerminalStatus,IfcAlignmentTerminalRequest,IfcAlignmentTerminalReport,IfcAlignmentTerminalTarget,IfcAlignmentTerminalTargetReport,IfcAlignmentDiagnostic,IfcAlignmentDiagnosticCode} from './🧬️schema/👁️mvd/🧩️concepts/📐️alignment/types.ts';
export type {IfcBodyTessellationRequest,IfcBodyTessellationReport,IfcConceptTarget,IfcConceptTargetReport,IfcConceptDiagnostic,IfcConceptDiagnosticCode,IfcConceptStatus,IfcConceptSource} from './🧬️schema/👁️mvd/🧩️concepts/🔺️tessellation/types.ts';
export {ifc4x3Catalog,ifcAttributeDeclarations as ifc4x3AttributeDeclarations,ifcIsSubtype as ifc4x3IsSubtype,validateIfc4x3Snapshot} from "./🧬️schema/📚️catalog/🟦️.ts";
export type {IfcCatalog as Ifc4x3Catalog,IfcDiagnostic as Ifc4x3Diagnostic,IfcTypeExpression as Ifc4x3TypeExpression,IfcAttributeDeclaration as Ifc4x3AttributeDeclaration,IfcEntityDeclaration as Ifc4x3EntityDeclaration,IfcTypeDeclaration as Ifc4x3TypeDeclaration} from "./🧬️schema/📚️catalog/🟦️.ts";
export {applyIfcDiff as applyIfc4x3Diff,applyIfcDiffAsync as applyIfc4x3DiffAsync,applyIfcDiffTransaction as applyIfc4x3DiffTransaction,applyIfcDiffTransactionAsync as applyIfc4x3DiffTransactionAsync,inverseIfcDiff as inverseIfc4x3Diff,inverseIfcDiffAsync as inverseIfc4x3DiffAsync,absorbIfcDiff as absorbIfc4x3Diff,absorbIfcDiffAsync as absorbIfc4x3DiffAsync,composeIfcDiff as composeIfc4x3Diff,composeIfcDiffAsync as composeIfc4x3DiffAsync,IfcEditError as Ifc4x3EditError} from "./🧬️schema/🔺️diff/🟦️.ts";
export type {IfcDiff as Ifc4x3Diff,IfcApplyOptions as Ifc4x3ApplyOptions,IfcEditProgress as Ifc4x3EditProgress,IfcDiffTransaction as Ifc4x3DiffTransaction} from "./🧬️schema/🔺️diff/🟦️.ts";
export {ifcMutationDiff as ifc4x3MutationDiff,ifcMutationDiffAsync as ifc4x3MutationDiffAsync,applyIfcMutation as applyIfc4x3Mutation,applyIfcMutationAsync as applyIfc4x3MutationAsync,inverseIfcMutation as inverseIfc4x3Mutation,inverseIfcMutationAsync as inverseIfc4x3MutationAsync,IfcEditHistory as Ifc4x3EditHistory} from "./🧬️schema/🧬️mutations/🟦️.ts";
export type {Ifc4x3Mutation,IfcEditEvent as Ifc4x3EditEvent} from "./🧬️schema/🧬️mutations/🟦️.ts";
export {parseIfc4x3Step,writeIfc4x3Step,writeIfc4x3StepChunks,IfcStepError} from "./🚪️io/step.ts";
export type {IfcIoControl} from "./🚪️io/step.ts";
export {extractIfc4x3Triangles} from "./🚪️io/geometry.ts";
export type {IfcExchangeDiagnostic,IfcExchangeOutcome,IfcTriangleMesh,IfcGeometryControl,IfcCurveSampling} from "./🚪️io/geometry.ts";
export {ifc4x3ToGltf,gltfToIfc4x3,writeIfcGltfGlb,readIfcGltfGlb} from "./🚪️io/gltf.ts";
export {bimSpatialToIfc4x3,ifc4x3ToBimSpatial} from "./🚪️io/bim.ts";
export {fem3dToIfc4x3,ifc4x3ToFem3d} from "./🚪️io/fem.ts";
export {compileIfc4x3Express,validateIfc4x3Express,parseExpressExpression,evaluateExpressExpression,ExpressEvaluator,ExpressEvaluationError,ExpressParser,ExpressSyntaxError} from './🧬️schema/⚖️validation/index.ts';
export type {ExpressProgram,ExpressExpression,ExpressStatement,ExpressVariable,ExpressFunction,ExpressRule,ExpressGlobalRule,ExpressInverse,ExpressControl,ExpressDiagnostic,ExpressCompilation,ExpressValue,ExpressScope,ExpressRuleResult,IfcExpressValidation} from './🧬️schema/⚖️validation/index.ts';
export {validateIfc4x3Domains} from "./🧬️schema/⚖️validation/index.ts";

export {ifcTemplateIdentityKeys,ifcTemplateIdentityKeysAsync} from './🧬️schema/🏷️templates/✍️apply/🟦️.ts';
export {executeIfc4x3Requirements} from './🧬️schema/👁️mvd/🧾️requirements/🟦️.ts';
export type {IfcRequirementsRequest,IfcRequirementsReport,IfcRequirementSelection,IfcRequirementResult,IfcRequirementCoverage,IfcRequirementChild,IfcBodyRequirementKey} from './🧬️schema/👁️mvd/🧾️requirements/types.ts';
export type {IfcTemplateApplication,IfcTemplateSelection,IfcTemplateIdentity,IfcTemplateReference} from './🧬️schema/🏷️templates/✍️apply/🟦️.ts';

export {previewIfc4x3Type,resolveIfc4x3TypeRepresentations,type IfcTypePreviewMesh,type IfcTypeRepresentationLeaf} from "./🚪️io/type-preview.ts";

export {decodeIfc4x3PixelTexture,type IfcPixelTexturePayload} from "./🚪️io/pixel-texture.ts";

export {decodeIfc4x3IndexedTextureMap,type IfcIndexedTextureCoordinates} from "./🚪️io/indexed-uv.ts";

export {composeIfc4x3Texture,composeIfc4x3TexturesForItems,type IfcDirectTexturePayload} from "./🚪️io/texture-compose.ts";

export {discoverIfc4x3TextureMaps,type IfcDirectTextureMap} from "./🚪️io/texture-discovery.ts";
