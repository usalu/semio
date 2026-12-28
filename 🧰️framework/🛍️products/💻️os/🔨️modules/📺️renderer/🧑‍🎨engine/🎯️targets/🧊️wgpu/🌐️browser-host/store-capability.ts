/** 🏪️ Reads the deployment-owned Store capability without inferring absence from network errors. */
export function readWgpuExtensionStoreCapability(document: Pick<Document, "querySelectorAll">): boolean {
  const markers = document.querySelectorAll('meta[name="semio-extension-store"]');
  if (markers.length !== 1) throw new Error("browser extension Store deployment capability is missing or ambiguous");
  const value = markers[0]!.getAttribute("content");
  if (value === "configured") return true;
  if (value === "static") return false;
  throw new Error("browser extension Store deployment capability is invalid");
}
