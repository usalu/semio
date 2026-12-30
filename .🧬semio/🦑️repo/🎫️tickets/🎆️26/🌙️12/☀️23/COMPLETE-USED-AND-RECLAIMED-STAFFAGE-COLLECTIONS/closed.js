export const meta = { name: 'staffage-closed-solids', description: 'Makes solids with coincident edges closed and manifold', phases: [{ title: 'Fixes' }] }
const K = '/private/tmp/K'
const DONE = { type: 'object', properties: { published: { type: 'boolean' }, open: { type: 'string' } }, required: ['published', 'open'] }
return parallel(args.map(({ slug, finding }) => async () => {
  for (let attempt = 0; attempt < 4; attempt++) {
    const r = await agent(`Published staffage asset \`${slug}\` (realistic). K = ${K} (work from the real path: cd "$(readlink ${K})"). Rules: K/brief.md sections "Tools" and "Done means". The model audit \`python3 slot.py $BUN findings.ts ${slug} 2>/dev/null | grep -A300 'findings$'\` reports solids that are not watertight because edges coincide: ${finding} Correct them by hand in K/assets/${slug}/ so that every solid is a closed, manifold body (true small gaps between neighbours, parts that end at a ring or butt without sharing an edge, separate solids, or one outline without a repeated edge), in all lists (body, thermal, structure), without changing the look, bone ids or poses; restate a thermal area only if the validator asks for it. K/reports/reclaimed-pv-module-pallet.md and K/reports/used-split-outdoor-unit.md (last sections) show two such corrections. Then: findings.ts 0 findings, prove-every-pose.ts 0 misses, ground.ts no new dip, full proof VALID; publish; both style checks for the five styles; a note in the report.`, { label: slug, phase: 'Fixes', schema: DONE, agentType: 'general-purpose', ...(attempt < 2 ? { model: 'fable', effort: 'medium' } : { model: 'opus', effort: 'high' }) }).catch(() => null)
    if (r && r.published) return { slug, ...r }
  }
  return { slug, published: false }
}))
