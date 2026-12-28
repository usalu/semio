import{test,expect}from"bun:test";import Ajv from"ajv";import{Database}from"bun:sqlite";import law from"./🔣️.json";import schema from"./🧬️.json";test("original command grammar matches independent portable field reads",()=>{expect(new Ajv({strict:true}).validate(schema,law)).toBe(true);const db=new Database(":memory:");for(const row of law.cases){const wire=new Uint8Array(row.wire);let i=1;const varint=()=>{let n=0n;for(let shift=0n;shift<70n;shift+=7n){const b=wire[i++];n|=BigInt(b&127)<<shift;if(b<128)return n}throw Error("overflow")};expect(wire[0]).toBe(row.tag);expect(varint().toString()).toBe(row.seq);for(const expected of row.fields){const n=Number(varint());expect(Array.from(wire.subarray(i,i+n))).toEqual(expected);i+=n}expect(db.query("select ?=? as exact").get(i,wire.length)).toEqual({exact:1})}expect(law.trailingAccepted).toBe(false);db.close()});

test("large parent layouts match SQLite release-grant boundaries", () => {
  const db = new Database(":memory:");
  try {
    const select = db.query(`SELECT $pack > $limit AS pagedPack,
      $spr > $limit OR $pack > $limit AS pagedSpr`);
    const {releaseBytes, cases} = law.largeArchiveParent;
    for (const {packBytes, sprBytes, pagedPack} of cases) {
      expect(select.get({$pack: packBytes, $spr: sprBytes, $limit: releaseBytes})).toEqual({pagedPack: Number(pagedPack), pagedSpr: Number(sprBytes > releaseBytes || packBytes > releaseBytes)});
    }
  } finally {
    db.close();
  }
});
