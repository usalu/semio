export class LayerAdapter {
  constructor(decoder, identity, maxRetained) {
    if (!identity || !Number.isSafeInteger(maxRetained) || maxRetained < 0) throw Error('admission');
    this.decoder = decoder; this.identity = identity; this.maxRetained = maxRetained;
    this.retained = 0; this.phase = 'decoding'; this.image = null;
  }
  advance(identity, grant) {
    if (identity !== this.identity || this.phase !== 'decoding') throw Error('state');
    const demand = this.decoder.demand();
    if (demand.work > grant.work || demand.capacity > grant.capacity || this.retained + demand.capacity > this.maxRetained) return false;
    const result = this.decoder.step(demand);
    if (result.work > demand.work || result.capacity > demand.capacity || result.released > this.retained) throw Error('receipt');
    this.retained += result.capacity - result.released;
    if (result.error) { this.phase = 'retiring'; return true; }
    if (result.done) { this.image = result.image; this.phase = 'ready'; }
    return true;
  }
  take() {
    if (this.phase !== 'ready') throw Error('incomplete');
    const image = this.image; this.image = null; this.phase = 'retiring'; return image;
  }
  cancel() {
    if (this.phase === 'closed') throw Error('closed');
    this.image = null; this.decoder.cancel(); this.phase = 'retiring';
  }
  retire(grant) {
    if (this.phase !== 'retiring') throw Error('state');
    const demand = this.decoder.closeDemand();
    if (demand.work > grant.work || demand.release > grant.release) return false;
    const receipt = this.decoder.close(demand);
    if (receipt.release > demand.release || receipt.release > this.retained || receipt.work > demand.work) throw Error('receipt');
    this.retained -= receipt.release;
    if (receipt.done) { if (this.retained !== 0) throw Error('retained'); this.phase = 'closed'; }
    return true;
  }
}
