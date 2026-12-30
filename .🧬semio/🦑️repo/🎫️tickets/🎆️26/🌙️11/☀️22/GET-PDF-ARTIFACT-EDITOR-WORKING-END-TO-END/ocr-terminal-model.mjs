export function evaluate(events) {
  const s = { owners:1, offset:0, loan:null, buffer:false, accepted:false, fenced:false, settled:false, eof:false, final:false, published:false, result:'pending' };
  for (const e of events) {
    if (s.result !== 'pending' || e.identity !== 'job:operation:generation') return { ...s, result:'invalid' };
    const fail = () => ({ ...s, result:'invalid' });
    switch (e.kind) {
      case 'denied': if (!['read','ack','release','cancel','final'].includes(e.op)) return fail(); break;
      case 'owner-add': if (s.fenced) return fail(); s.owners++; break;
      case 'owner-drop': if (!s.owners) return fail(); if (--s.owners === 0) s.fenced = true; break;
      case 'loan': if (s.fenced || s.eof || s.loan || s.buffer || e.offset !== s.offset || !Number.isInteger(e.size) || e.size < 1 || e.size > 4) return fail(); s.loan = {offset:e.offset,size:e.size}; s.buffer = true; s.accepted = false; break;
      case 'sink': if (s.fenced || !s.loan || !s.buffer || s.accepted) return fail(); s.accepted = true; break;
      case 'ack': if (!s.loan || e.offset !== s.loan.offset || e.size !== s.loan.size || (!s.accepted && !s.fenced)) return fail(); s.offset += s.loan.size; s.loan = null; break;
      case 'release': if (!s.buffer || (s.loan && !s.fenced)) return fail(); s.buffer = false; break;
      case 'cancel': if (s.fenced || s.published) return fail(); s.fenced = true; break;
      case 'settle': if (!s.fenced || s.settled) return fail(); s.settled = true; break;
      case 'eof': if (s.eof || s.loan) return fail(); s.eof = true; break;
      case 'final': if (!s.eof || s.final || s.loan || e.acknowledged !== true || e.closed !== true) return fail(); s.final = true; break;
      case 'publish': if (s.fenced || !s.owners || !s.final || s.buffer || s.published) return fail(); s.published = true; break;
      case 'finish': if (!s.final || s.loan || s.buffer || (s.fenced ? !s.settled || s.published : !s.published)) return fail(); s.result = s.fenced ? 'cancelled' : 'success'; break;
      default: return fail();
    }
  }
  return s;
}
