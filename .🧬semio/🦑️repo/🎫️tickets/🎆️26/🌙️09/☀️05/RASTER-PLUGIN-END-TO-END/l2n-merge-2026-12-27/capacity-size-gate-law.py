import sys
R=sys.argv[1]
def sub(p,old,new):
    s=open(p).read(); assert s.count(old)==1,(p[-60:],old[:60],s.count(old)); open(p,'w').write(s.replace(old,new))
M=R+"/🧰️framework/🛍️products/💻️os/🔨️modules/"
T=M+"📺️renderer/🧑‍🎨engine/🧪️tests/💾️saved-state/📏️document-size.ts"
sub(T,'''  it("asks to view read-only as a question without options"''','''  it("keeps the saved bytes when any later write, an undo included, passes the limit, and counts exactly what the reader opens", () => {
    const maximum = 4_096;
    const written = (pack: number, history: number) => ({ parent_pack: new Uint8Array(pack), parent_spr: new Uint8Array(history), members: [] });
    const writes = [written(1_024, 1_024), written(1_024, 1_536), written(2_048, 1_900), written(512, 3_000), written(2_048, 3_100), written(2_048, 3_200)];
    let saved: Uint8Array | null = null;
    const kept = writes.map((document) => {
      const bytes = encodeSavableArchiveV1(document, maximum);
      if (bytes !== null) saved = bytes;
      return bytes !== null;
    });
    expect(kept).toEqual([true, true, true, true, false, false]);
    expect(saved!.length).toBeLessThanOrEqual(maximum);
    const reopened = decodeDocumentArchiveBytes(saved!);
    expect([reopened.parent_pack.length, reopened.parent_spr.length]).toEqual([512, 3_000]);
    for (const document of writes) expect(archiveExcessV1(document, maximum) === null).toBe(document.parent_pack.length + document.parent_spr.length <= maximum);
  });

  it("asks to view read-only as a question without options"''')
H=M+"🔌️plugin/🧵️instance/🖼️render/📥️staging/📜️history-view/🦀️.rs"
sub(H,"history_full_percent: self.stores.store.history_full_percent().max(semio_os_kernel::document_archive_full_percent()),","history_full_percent: self.stores.store.history_full_percent(),")
