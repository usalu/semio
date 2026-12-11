/** 🗑️ Requires the operator to identify the disposable signed document explicitly. */
export function requireDisposableDocument(env) {
  const id = env.SEMIO_SIGNED_DOCUMENT_ID;
  if (!id || env.SEMIO_SIGNED_DISPOSABLE_DOCUMENT_ID !== id) throw new Error("Explicit disposable document identity must equal the signed document identity");
  return id;
}
