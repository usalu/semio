export function photoHistoryWitness(lines: readonly string[], expectedNames: readonly string[]) {
  const streams: string[] = [], frames: { stream: string; assetId: string }[] = [], priors: { assetId: string; fileName: string }[] = [];
  for (const line of lines) {
    const created = line.match(/^\s*create-stream stream \{ id=([^\s}]+).*?frames \[[^\]]+\] \{\s*\d+\s+[^\s]+\s+([^\s}]+)/u);
    if (created) { streams.push(created[1]!); frames.push({ stream: created[1]!, assetId: created[2]! }); continue; }
    const added = line.match(/^\s*add-stream-frame id=([^\s}]+).*?asset-id=([^\s}]+)/u);
    if (added) { frames.push({ stream: added[1]!, assetId: added[2]! }); continue; }
    const prior = line.match(/^\s*set-frame-prior prior \{ asset-id=([^\s}]+) file-name=([^\s}]+)/u);
    if (prior) priors.push({ assetId: prior[1]!, fileName: prior[2]! });
  }
  const frameIds = frames.map(frame => frame.assetId), names = expectedNames.map(name => { const matches = priors.filter(prior => prior.fileName === name && frameIds.includes(prior.assetId)); return { name, matched: matches.length === 1, assetId: matches.length === 1 ? matches[0]!.assetId : null }; });
  return { streams, frames, frameIds, priors, names, ok: streams.length === 1 && frames.length === expectedNames.length && frames.every(frame => frame.stream === streams[0]) && new Set(frameIds).size === frames.length && names.every(name => name.matched) && new Set(names.map(name => name.assetId)).size === names.length };
}
