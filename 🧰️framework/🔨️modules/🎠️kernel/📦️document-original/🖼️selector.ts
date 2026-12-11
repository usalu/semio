/** 🖼️ A selector resolves only in its mounted document, never by URL. */
export interface DocumentOriginalImageSelector { readonly linkId:string; readonly hash:string }
/** 🔒️ Admits canonical BLAKE3 selectors with a bounded UTF-8 link ID. */
export function documentOriginalImageSelector(linkId:string,hash:string):DocumentOriginalImageSelector | undefined {
  const n=new TextEncoder().encode(linkId).byteLength;
  return n>0 && n<=256 && /^blake3:[0-9a-f]{64}$/.test(hash)?{linkId,hash}:undefined;
}
