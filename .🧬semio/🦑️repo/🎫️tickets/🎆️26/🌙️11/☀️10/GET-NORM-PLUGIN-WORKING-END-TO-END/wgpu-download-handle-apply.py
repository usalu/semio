from pathlib import Path
import io, tarfile
r=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu')
types=next(r.rglob('🐚️plugin-bridge/🧾️typed-operations-and-handle/🟦️.ts'))
handle=next(r.rglob('🔌️plugin-module-loader/🔌️plugin-handle/🟦️.ts'))
frame=next(r.rglob('🎞️frame-worker/📤️segmented-download/🟦️.ts'))
paths=(types,handle,frame);before={p:p.read_bytes() for p in paths};times={p:p.stat().st_mtime_ns for p in paths}
def sub(s,a,b):
 assert s.count(a)==1,(a,s.count(a));return s.replace(a,b)
s=before[types].decode();a='  readonly createApp: (appId: string) => Promise<number>;';b='''  readonly takeWgpuDownloads: (instanceId: number) => WgpuDownload[];
  readonly subscribeWgpuDownloads: (listener: (instanceId: number) => void) => () => void;
  readonly takeSegmentedDownloadChunk: (instanceId: number, operationId: bigint) => Promise<Uint8Array | undefined>;
  readonly mountedDownloadStep: (instanceId: number, operationId: bigint, generation: bigint, offset: bigint, length: number, action: "read" | "acknowledge" | "close" | "cancel") => Promise<{ chunk?: { offset: bigint; bytes?: Uint8Array; outputClosed: boolean }; acknowledged: boolean; sourceClosed: boolean }>;
''';s=sub(s,a,b+a);changes={types:s}
s=before[handle].decode();s=sub(s,'import { operationCompletionPublication,','import { completeWgpuDownload, retireWgpuDownloads, subscribeWgpuDownloads, takeWgpuDownloads, operationCompletionPublication,')
s=sub(s,'  const timerOwners = new Map<number, () => void>();','''  const timerOwners = new Map<number, () => void>();
  const downloadOwners = new Map<number, () => void>();
  const downloadListeners = new Set<(instanceId: number) => void>();''')
s=sub(s,'      actorIdByInstance.set(instanceId, actorId);','''      actorIdByInstance.set(instanceId, actorId);
      downloadOwners.set(instanceId, subscribeWgpuDownloads(instanceId, () => { for (const listener of downloadListeners) listener(instanceId); }));''')
s=sub(s,'channel.onOperationCompleted((completion) => stashOperationPublication(instanceId, operationCompletionPublication(completion)));','channel.onOperationCompleted((completion) => { completeWgpuDownload(instanceId, completion.operation); stashOperationPublication(instanceId, operationCompletionPublication(completion)); });')
s=sub(s,'      closingInstances.add(instanceId);','''      closingInstances.add(instanceId);
      downloadOwners.get(instanceId)?.(); downloadOwners.delete(instanceId);
      retireWgpuDownloads(instanceId);''')
anchor='    handleAction: (instanceId, invocation, viewState, dispatch) =>'
b='''    takeWgpuDownloads: instanceId => { requireActorId(instanceId); return takeWgpuDownloads(instanceId); },
    subscribeWgpuDownloads: listener => { downloadListeners.add(listener); for (const instanceId of actorIdByInstance.keys()) listener(instanceId); return () => { downloadListeners.delete(listener); }; },
    takeSegmentedDownloadChunk: (instanceId, operationId) => shardClient.takeSegmentedDownloadChunk(requireActorId(instanceId), instanceId, operationId),
    mountedDownloadStep: (instanceId, operationId, generation, offset, length, action) => shardClient.mountedDownloadStep(requireActorId(instanceId), instanceId, operationId, generation, offset, length, action),
''';s=sub(s,anchor,b+anchor);changes[handle]=s
s=before[frame].decode();s='import { CLAIMED_DOWNLOAD_MARKER_PREFIX, claimedDownloadHandle, drainClaimedDownload } from "../../../../🧱️elements/📤️ClaimedDownload/🟦️.ts";\n'+s
a='''        await drainSegmentedMediaExport(value.filename, value.mimeType, value.data, value.encoding, operation => handle.takeSegmentedDownloadChunk(item.instanceId, operation), {
          signal: bootAbort.signal,
          sinkFactory: async (filename, mimeType) => {'''
b='''        const sinkFactory = async (filename: string, mimeType: string) => {'''
s=sub(s,a,b)
a='''          },
        });
        pending.shift();'''
b='''        };
        if (value.encoding.startsWith(CLAIMED_DOWNLOAD_MARKER_PREFIX)) {
          const { source, maximumBytes } = claimedDownloadHandle(value.data, value.encoding);
          await drainClaimedDownload({ source, maximumBytes, filename: value.filename, mimeType: value.mimeType, signal: bootAbort.signal, sinkFactory, transport: { step: async (action, offset, length) => ({ ...await handle.mountedDownloadStep(item.instanceId, source.operation, source.generation, offset, length, action), receipt: source }) } });
        } else {
          await drainSegmentedMediaExport(value.filename, value.mimeType, value.data, value.encoding, operation => handle.takeSegmentedDownloadChunk(item.instanceId, operation), { signal: bootAbort.signal, sinkFactory });
        }
        pending.shift();''';s=sub(s,a,b);changes[frame]=s
backup=Path('/Users/ueli/.cache/semio-norms-custody/wgpu-download-handle-pre-20261213T2157Z.tar.gz');assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
 for p,b in before.items():
  info=tarfile.TarInfo(str(p));info.size=len(b);dest.addfile(info,io.BytesIO(b))
assert all(p.read_bytes()==b and p.stat().st_mtime_ns==times[p] for p,b in before.items())
for p,s in changes.items():p.write_text(s)
print('installed WGPU download handle',backup)
