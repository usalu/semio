"""📦 Admit typed download reads and retirement through authentic actor funds."""
from hashlib import sha256
import difflib
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-typed-download-actor-funds-dec13"
packed = generated / "wgpu-typed-download-guest-dec13.zip"
capture = generated / "wgpu-typed-download-guest-dec13-typed-download-actor-funds-dependencies-peer.zip"
parent_hash = "a9364326bf4806db68d8a9525b9cb8d691d0791792040af0b8570b1e241b945e"
funding, signed = json.loads((ticket / "typed-download-funded-host-ports-dec13.json").read_text())

def digest(data):
    return sha256(data).hexdigest()

def one(text, previous, updated):
    assert text.count(previous) == 1, previous
    return text.replace(previous, updated, 1)

assert digest(packed.read_bytes()) == parent_hash
with ZipFile(packed) as source, ZipFile(capture) as peer:
    final = json.loads(source.read("stage.json"))
    guard = json.loads(peer.read("manifest.json"))
    assert not guard["guardFailures"]
    final["id"] = name
    final["parent"] = {"name": packed.name, "sha256": parent_hash}
    staged = {}
    unified = []

    for path in (funding, signed):
        peer_hash = guard["effective"][path]["sha256"]
        if path in final["bases"]:
            assert final["bases"][path] == peer_hash
            before = source.read("tree/" + path)
            assert digest(before) == final["outputs"][path]
        else:
            before = peer.read("peer/" + peer_hash)
            assert digest(before) == peer_hash
        previous = before.decode()
        if path == funding:
            marker = "export interface OriginalGuestReactor"
            updated = one(previous, marker, """export interface OriginalTypedDownloadToken {
 readonly receiver: number;
 readonly operation: bigint;
 readonly generation: bigint;
 readonly sequence: number;
 readonly attempt: number;
}
export interface OriginalTypedDownloadCall<Outcome> extends OriginalWireReceipt {
 readonly workUnitsSpent: bigint;
 readonly outcome: Outcome;
 readonly refusal?: unknown;
}
export type OriginalTypedDownloadRead = { readonly tag: "chunk"; readonly val: Uint8Array }
 | { readonly tag: "complete" | "pending" | "unknown" };
export type OriginalTypedDownloadRetirement = "accepted" | "pending" | "unknown";
export interface OriginalTypedDownloadGuestJobs {
 readTypedDownload(origin: OriginalTypedDownloadToken, budget: OriginalJobBudgetWit): Promise<OriginalTypedDownloadCall<OriginalTypedDownloadRead>>;
 retireTypedDownload(origin: OriginalTypedDownloadToken, budget: OriginalJobBudgetWit): Promise<OriginalTypedDownloadCall<OriginalTypedDownloadRetirement>>;
}
""" + marker)
            marker = " async start(guest:OriginalGuestExports,"
            updated = one(updated, marker, """ /** 📥 Returns one typed download page only after authenticating the issued receipt. */
 readTypedDownload(jobs: Pick<OriginalTypedDownloadGuestJobs, "readTypedDownload">, origin: OriginalTypedDownloadToken): Promise<OriginalTypedDownloadCall<OriginalTypedDownloadRead>> {
  return this.#request(budget => jobs.readTypedDownload(origin, budget), true);
 }
 /** 🧺 Enrolls the exact original output using the cleanup crossing's retained grant. */
 retireTypedDownload(jobs: Pick<OriginalTypedDownloadGuestJobs, "retireTypedDownload">, origin: OriginalTypedDownloadToken): Promise<OriginalTypedDownloadCall<OriginalTypedDownloadRetirement>> {
  return this.#request(budget => jobs.retireTypedDownload(origin, budget));
 }
""" + marker)
            marker = ' cancelJob(job:bigint):Promise<void>{return originalSourceJob(this.#source,()=>{},originalJobWallUs(),(funds)=>funds.cancel(this.#guest.jobs,job,{held:this.#held}),true)}'
            updated = one(updated, marker, marker + """
 #typedDownloads(): OriginalTypedDownloadGuestJobs {
  const jobs = this.#guest.jobs as OriginalGuestJobs & Partial<OriginalTypedDownloadGuestJobs>;
  if (typeof jobs.readTypedDownload !== "function" || typeof jobs.retireTypedDownload !== "function") {
   throw new Error("typed-download.guest-exports-missing");
  }
  return jobs as OriginalGuestJobs & OriginalTypedDownloadGuestJobs;
 }
 async readTypedDownload(origin: OriginalTypedDownloadToken): Promise<OriginalTypedDownloadCall<OriginalTypedDownloadRead>> {
  const jobs = this.#typedDownloads();
  await this.#context();
  return originalSourceJob(this.#source, () => {}, originalJobWallUs(), funds => funds.readTypedDownload(jobs, origin));
 }
 async retireTypedDownload(origin: OriginalTypedDownloadToken): Promise<OriginalTypedDownloadCall<OriginalTypedDownloadRetirement>> {
  const jobs = this.#typedDownloads();
  await this.#context();
  return originalSourceJob(this.#source, () => {}, originalJobWallUs(), funds => funds.retireTypedDownload(jobs, origin), true);
 }""")
        else:
            marker = '["jobs.cancelJob", args => driver().cancelJob(args[0])]]);'
            updated = one(previous, marker, """["jobs.cancelJob", args => driver().cancelJob(args[0])],
    ["jobs.readTypedDownload", args => driver().readTypedDownload(args[0])],
    ["jobs.retireTypedDownload", args => driver().retireTypedDownload(args[0])]]);""")
        staged[path] = updated.encode()
        final["bases"][path] = peer_hash
        final["outputs"][path] = digest(staged[path])
        unified.extend(difflib.unified_diff(previous.splitlines(keepends=True), updated.splitlines(keepends=True), "a/" + path, "b/" + path))

    result = generated / (name + ".zip")
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, checksum in sorted(final["outputs"].items()):
            value = staged[part] if part in staged else source.read("tree/" + part)
            assert digest(value) == checksum
            archive.writestr(ZipInfo("tree/" + part), value, compress_type=ZIP_DEFLATED)
    with (ticket / "typed-download-funded-actor-dec13.guarded.patch").open("x", encoding="utf-8") as patch:
        patch.writelines(unified)
print(digest(result.read_bytes()), len(final["outputs"]))
