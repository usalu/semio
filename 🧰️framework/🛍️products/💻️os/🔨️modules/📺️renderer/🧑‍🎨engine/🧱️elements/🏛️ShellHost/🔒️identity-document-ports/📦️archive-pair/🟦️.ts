/** 📦️ Snapshots a separate pack/SPR pair, or decodes an already framed archive. */
import { decodeDocumentArchiveBytes, type DocumentArchivePack } from "@semio-tech/framework/wire-contracts";

export function documentArchivePairV1(pack: Uint8Array, spr: Uint8Array): DocumentArchivePack {
  return spr.length === 0 ? decodeDocumentArchiveBytes(pack) : { parent_pack: Uint8Array.from(pack), parent_spr: Uint8Array.from(spr), members: [] };
}
