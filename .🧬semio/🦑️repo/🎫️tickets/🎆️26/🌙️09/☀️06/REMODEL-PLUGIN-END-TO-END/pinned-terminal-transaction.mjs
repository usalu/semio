/** ↩️ Restores every replaced file when a rename or post-write verification fails. */
export async function installVerifiedFiles({ count, install, verify, restore }) {
  let changed = 0;
  try {
    for (; changed < count; changed++) await install(changed);
    await verify();
  } catch (cause) {
    const failures = [];
    for (let index = changed - 1; index >= 0; index--) {
      try { await restore(index); } catch (error) { failures.push(error); }
    }
    if (failures.length) {
      const error = new AggregateError([cause, ...failures], "overlay failed and rollback was incomplete", { cause });
      error.rollbackIncomplete = true;
      throw error;
    }
    throw cause;
  }
}
