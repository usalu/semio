from pathlib import Path
import os, difflib

root = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects')
changes = {}
def replace(path, before, after):
    source = changes.get(path, path.read_text())
    assert source.count(before) == 1, (path, before[:80], source.count(before))
    changes[path] = source.replace(before, after)

p = root / 'operation-completions.ts'
replace(p, 'type Birth = { child: object; owner:', 'type Transition = { birth: Birth; from: string; to: string };\ntype Birth = { currentGeneration: string; transition?: Transition; child: object; owner:')
replace(p, '  private readonly acknowledgements = new WeakMap<object, Birth>();', '  private readonly acknowledgements = new WeakMap<object, Birth>();\n  private readonly transitions = new WeakMap<object, Transition>();')
replace(p, 'this.births.set(id, { child, owner:', 'this.births.set(id, { currentGeneration: started.generation, child, owner:')
replace(p, '''    const id = key(operation.toString(), generation.toString());
    const birth = this.births.get(id);
    if (!birth || birth.child !== child || birth.token !== undefined) return undefined;''', '''    const birth = this.current(child, operation, generation);
    if (!birth || birth.token !== undefined || birth.transition) return undefined;
    const id = key(birth.started.operationId, birth.started.generation);''')
replace(p, '  observe(child: object, token: TypedOperationToken, acknowledgement: object, guestFault?: string): boolean {', '''  private current(child: object, operation: bigint, generation: bigint): Birth | undefined {
    const matches = [...this.births.values()].filter(birth => birth.child === child && !birth.emitted && birth.started.operationId === operation.toString() && birth.currentGeneration === generation.toString());
    return matches.length === 1 ? matches[0] : undefined;
  }

  /** 🧾️ Holds one exact Store generation transition until its original page acknowledgement succeeds. */
  observeArtifact(child: object, token: TypedOperationToken, acknowledgement: object, payload: Uint8Array): boolean {
    const candidates = [...this.births.values()].filter(birth => birth.child === child && !birth.emitted && birth.token === undefined && birth.owner.instanceId === token.receiver && birth.started.operationId === token.operation.toString());
    if (!candidates.length) return false;
    if (payload.byteLength > 96) throw Error("operation-generation-invalid-receipt");
    let text: string; try { text = new TextDecoder("utf-8", { fatal: true }).decode(payload); } catch { throw Error("operation-generation-invalid-receipt"); }
    const match = /^\\{"generationBefore":(0|[1-9][0-9]{0,19}),"generationAfter":(0|[1-9][0-9]{0,19})\\}$/u.exec(text);
    if (!match) throw Error("operation-generation-invalid-receipt");
    const before = BigInt(match[1]!), after = BigInt(match[2]!);
    if (before > 0xffffffffffffffffn || after > 0xffffffffffffffffn || after <= before || after !== token.generation) throw Error("operation-generation-invalid-receipt");
    const matches = candidates.filter(birth => birth.currentGeneration === before.toString());
    if (matches.length !== 1 || matches[0]!.transition) throw Error("operation-generation-owner-mismatch");
    const birth = matches[0]!, transition = { birth, from: before.toString(), to: after.toString() };
    birth.reads?.abort(); birth.reads = undefined;
    birth.transition = transition; this.transitions.set(acknowledgement, transition);
    return true;
  }

  observe(child: object, token: TypedOperationToken, acknowledgement: object, guestFault?: string): boolean {''')
replace(p, '''    const birth = this.births.get(key(token.operation.toString(), token.generation.toString()));
    if (!birth || birth.child !== child || birth.owner.instanceId !== token.receiver) return false;''', '''    const birth = this.current(child, token.operation, token.generation);
    if (!birth || birth.transition || birth.owner.instanceId !== token.receiver) return false;''')
replace(p, '''    const birth = this.acknowledgements.get(acknowledgement);
    if (!birth || birth.child !== child || this.births.get(key(birth.started.operationId, birth.started.generation)) !== birth) return;''', '''    const transition = this.transitions.get(acknowledgement);
    if (transition) {
      const birth = transition.birth;
      if (birth.child !== child || birth.transition !== transition || birth.currentGeneration !== transition.from || this.births.get(key(birth.started.operationId, birth.started.generation)) !== birth) return;
      this.transitions.delete(acknowledgement); birth.transition = undefined; birth.currentGeneration = transition.to;
      return;
    }
    const birth = this.acknowledgements.get(acknowledgement);
    if (!birth || birth.child !== child || this.births.get(key(birth.started.operationId, birth.started.generation)) !== birth) return;''')

p = root / '🟦️.ts'
replace(p, '    const terminalPages: { page: NonNullable<ReturnType<typeof typedOperationResult>>; acknowledgement: object; fault?: string }[] = [];', '    const terminalPages: { page: NonNullable<ReturnType<typeof typedOperationResult>>; acknowledgement: object; fault?: string }[] = [];\n    const artifactReceipts: { page: NonNullable<ReturnType<typeof typedOperationResult>>; acknowledgement: object }[] = [];')
replace(p, '''          acknowledgements.push(acknowledgement);
          if (retained !== undefined || page.lane === TYPED_OPERATION_LANE_TERMINAL''', '''          acknowledgements.push(acknowledgement);
          if (answer.artifact) artifactReceipts.push({ page, acknowledgement });
          if (retained !== undefined || page.lane === TYPED_OPERATION_LANE_TERMINAL''')
replace(p, '    for (const { page, acknowledgement, fault } of terminalPages) {', '''    for (const { page, acknowledgement } of artifactReceipts) {
      if (typeof source === "object" && source.child === this.session.child) { source.assertCurrent(); this.session.operationCompletions.observeArtifact(source.child, page.token, acknowledgement, page.payload); }
    }
    for (const { page, acknowledgement, fault } of terminalPages) {''')

if os.getenv('OPERATION_GENERATION_APPLY') == '1':
    for path, source in changes.items(): path.write_text(source)
if os.getenv('OPERATION_GENERATION_PATCH') == '1':
    output = Path(__file__).with_name('operation-generation-transition.patch')
    output.write_text(''.join(''.join(difflib.unified_diff(path.read_text().splitlines(True), source.splitlines(True), fromfile='a/'+str(path), tofile='b/'+str(path))) for path, source in changes.items()))
print('operation generation transition staged; unapplied')
