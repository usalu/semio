export function createHeldAdmission(sameOwner = (a, b) => a === b) {
  const lifecycles = new WeakMap(), entries = new WeakMap(), authentic = new WeakSet();
  function reserve(controller, action, delivers, file) {
    const record = { controller, action, delivers, file, state:'waiting' };
    const lifecycle = { started() {} };
    authentic.add(record); lifecycles.set(lifecycle,record);
    return { lifecycle, retire() { if (record.state === 'waiting') record.state = 'retired'; } };
  }
  function bind(lifecycle, entry) {
    const record = lifecycles.get(lifecycle);
    if (!record) return 'ordinary';
    if (record.state !== 'waiting' || entries.has(entry) || record.entry !== undefined || entry.controllerId !== record.controller || entry.action !== record.action) return 'rejected';
    record.entry = entry; entries.set(entry,record); return 'bound';
  }
  function authorize(entry, owner) {
    const record = entries.get(entry);
    if (!record || record.state !== 'waiting' || record.owner !== undefined || !owner) return false;
    record.owner = owner; return true;
  }
  function reservationForEntry(entry) { return entry ? entries.get(entry) : undefined; }
  function claim(owner, controller, delivers, current) {
    const record = owner.reservation;
    if (record === undefined) return {kind:'picker'};
    if (!authentic.has(record) || !record.owner || !sameOwner(record.owner, owner) || !current(owner) || record.state !== 'waiting' || record.controller !== controller || record.delivers !== delivers) return {kind:'rejected'};
    record.state = 'taken'; return {kind:'held',file:record.file};
  }
  return { reserve, bind, authorize, reservationForEntry, claim };
}
