/** 🧭 Proposed owner-held interfaces only; no implementation or authority is installed. */
import type {BrowserDocumentQueryOwner} from "../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🔍️document-query/🟦️.ts";
import type {WireFrontierSummary} from "@semio-tech/framework-replication";
import type {CheckpointEvidenceV1} from "./ifc-checkpoint-owner-wire";
import type {NativeSeedFactsV1} from "./native-seed-acceptance";

declare const actorBrand:unique symbol;
declare const creationBrand:unique symbol;
declare const readBrand:unique symbol;

/** 🧬 Held by the creator after it verifies the real Hub receipt and prepared checkpoint. */
export interface CreationCustodyV1 {
  readonly [creationBrand]:never;
  readonly scope:Readonly<{spaceId:string;documentId:string}>;
  readonly genesis:NativeSeedFactsV1["genesis"];
  assertCurrent():void;
}

/** 🪪 Held by the session worker for one exact mounted incarnation, never constructed from DOM labels. */
export interface MountedActorCustodyV1 {
  readonly [actorBrand]:never;
  readonly owner:BrowserDocumentQueryOwner;
  assertCurrent():void;
  insertPoint(signal:AbortSignal):Promise<Readonly<{expressId:number;frontier:WireFrontierSummary}>>;
  retypeWall(expressId:number,signal:AbortSignal):Promise<Readonly<{expressId:number;globalId:string;frontier:WireFrontierSummary}>>;
  checkIn(signal:AbortSignal):Promise<void>;
  captureRead(signal:AbortSignal):Promise<MountedReadCustodyV1>;
}

/** 🔐 Holds an admitted fresh selection, verified pair and native export under one quiescent actor frontier. */
export interface MountedReadCustodyV1 {
  readonly [readBrand]:never;
  readonly owner:BrowserDocumentQueryOwner;
  readonly checkpoint:CheckpointEvidenceV1 & Readonly<{frontier:WireFrontierSummary}>;
  readonly source:Readonly<{sha256:string;size:number;expressId:number;globalId:string;schema:"IFC4X3_ADD2"}>;
  assertCurrent():void;
  readExport(signal:AbortSignal):Promise<Uint8Array>;
  dispose():void;
}

/** 👥 The owning runner obtains these from genuinely independent authenticated session owners. */
export interface MountedPairCustodyV1 {
  readonly creation:CreationCustodyV1;
  readonly a:MountedActorCustodyV1;
  readonly b:MountedActorCustodyV1;
  assertDistinctAuthenticatedPrincipals(signal:AbortSignal):Promise<void>;
  publish(a:MountedReadCustodyV1,b:MountedReadCustodyV1,signal:AbortSignal):Promise<Readonly<{seed:NativeSeedFactsV1;sourceSha256:string}>>;
  dispose():void;
}
