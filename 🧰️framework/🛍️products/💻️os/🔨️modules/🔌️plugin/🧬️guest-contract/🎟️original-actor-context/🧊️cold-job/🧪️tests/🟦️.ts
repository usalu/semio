import{test,expect}from"bun:test";
import Ajv from"ajv";
import{Database}from"bun:sqlite";
import fixture from"./🧫️fixtures/🔣️.json"with{type:"json"};
import schema from"../🧬️schema/🔣️.json"with{type:"json"};

test("Core quiescence completes the actual actor-closure frontier", () => {
  const db = new Database(":memory:");
  try {
    const actual = db.query(`
      WITH receipt AS (
        SELECT json_extract(value, '$.event') AS event, json_extract(value, '$.next') AS current,
          lag(json_extract(value, '$.next')) OVER (ORDER BY key) AS previous
        FROM json_each(?)
      )
      SELECT current, previous FROM receipt WHERE event = 'actor-core-quiescent'
    `).get(JSON.stringify(fixture.cases[0].steps));
    expect(actual).toEqual({ current: "complete", previous: "close-actor" });
  } finally {
    db.close();
  }
});
test("cold job pages are contiguous within each progress or terminal output", () => {
  expect(new Ajv({strict:true}).compile(schema)(fixture)).toBe(true);
  const db=new Database(":memory:");
  try {
    for(const row of fixture.cases){
      let received=0, declared:number|undefined, progress=false;
      for(const step of row.steps){
        if(["running","done","failed","failure-published"].includes(step.event)){
          received=0;
          declared=(step as {length:number}).length;
          progress=step.event==="running";
        }
        if(step.event==="chunk"||step.event==="failure-chunk"){
          const next=db.query("SELECT ?=? AS contiguous").get((step as {offset:number}).offset,received) as {contiguous:number};
          expect(Boolean(next.contiguous),row.id).toBe(step.next!=="refused");
          if(next.contiguous)received+=(step as {length:number}).length;
        }
        if(step.event==="output-closed"||step.event==="failure-output-closed")expect(received===declared,row.id).toBe(step.next!=="refused");
        if(step.event==="output-acknowledged")expect(step.next,row.id).toBe(progress?"step":"close-jobs");
      }
    }
  } finally {db.close();}
});

test("start receipt source ownership is consistent",()=>{const db=new Database(":memory:");try{for(const row of fixture.startCases){const actual=(db.query("SELECT CASE WHEN ? THEN CASE WHEN NOT ? AND ? THEN 'publish-failure' ELSE 'refused' END WHEN ? AND NOT ? THEN 'step' WHEN NOT ? AND ? THEN 'start' ELSE 'refused' END AS next").get(row.refusal,row.admitted,row.returnedSource,row.admitted,row.returnedSource,row.admitted,row.returnedSource)as{next:string}).next;expect(actual).toBe(row.next);}}finally{db.close();}});

test("output acknowledgement precedes both genuine owner closures",()=>{const db=new Database(":memory:");try{for(const row of fixture.cases){const ack=row.steps.findIndex(step=>["output-acknowledged","failure-acknowledged"].includes(step.event)&&step.next==="close-jobs");if(ack<0)continue;const events=row.steps.slice(ack+1,ack+5).map(step=>step.event);const closed=(db.query("SELECT ?='close-jobs-pending' AND ?='close-jobs-closed' AND ?='close-output-pending' AND ?='close-output-closed' AS valid").get(...events as [string,string,string,string])as{valid:number}).valid;expect(closed,row.id).toBe(1);expect(row.steps[ack+4].next).toBe("close-actor");}}finally{db.close();}});

test("offered page range remains unchanged through copy until acknowledgement",()=>{const db=new Database(":memory:");try{for(const row of fixture.cases){let offered:{offset:number,length:number}|undefined;for(const step of row.steps){if((step.event==="chunk"||step.event==="failure-chunk")&&step.next!=="refused"){const page=step as{offset:number,length:number};if(page.length>0)offered={offset:page.offset,length:page.length};}if(step.event==="copied"){expect(offered).toBeDefined();const range=db.query("SELECT ? AS offset, ? AS length").get(offered!.offset,offered!.length)as{offset:number,length:number};expect(range).toEqual(offered);}if(step.event==="chunk-ack-pending"||step.event==="failure-chunk-ack-pending")expect(offered).toBeDefined();if(step.event==="chunk-acknowledged"||step.event==="failure-chunk-acknowledged"){expect(offered).toBeDefined();offered=undefined;}}}}finally{db.close();}});
