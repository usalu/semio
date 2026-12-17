import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{admitObservationV1,forecastHistoryV1}from"../🟦️.ts";
import rows from"./observation.json" with{type:"json"};

test("observations retain both memory measures and only trusted rows forecast",()=>{
 using db=new Database(":memory:");const oracle=db.query("SELECT json_type(?1,'$.peakChargedBytes')='integer' AND json_type(?1,'$.pressured')='false' AS trusted");
 for(const row of rows){const {name,accepted,trusted,...facts}=row,observation={v:1,key:"p@c|host|release|lib",outputBytes:0,wallMs:1,cpuMs:1,remainingMs:1,atMs:1,lines:10,...facts};let admitted;try{admitted=admitObservationV1(observation);}catch{}expect(Boolean(admitted),name).toBe(accepted);if(admitted){expect(forecastHistoryV1([admitted],10).length===1,name).toBe(trusted);expect(Boolean((oracle.get(JSON.stringify(observation)) as {trusted:number|null}).trusted)).toBe(trusted);}}
});
