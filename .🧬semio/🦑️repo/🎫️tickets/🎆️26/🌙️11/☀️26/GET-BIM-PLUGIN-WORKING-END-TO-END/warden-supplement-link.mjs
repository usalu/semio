export function project(x) {
 const linked = x.parentReserved > 0 && x.parentId === x.claimedParentId && x.physicalDescendant && x.parentLive && x.childLive && x.sameBoot && x.parentStartMatches && x.childStartMatches && x.receiptCurrent && x.parentEligible;
 return { linked, parent: x.parentReserved + (linked ? x.growthReserved : 0), child: x.growthReserved + (linked ? x.parentReserved : 0) };
}
